//! Python targets: requests, HTTPX and the standard library's `urllib.request`.

use super::{base64, has_duplicate_names};
use crate::json::{self, Syntax};
use crate::lit;
use crate::prepare::{Body, FormField, Prepared};
use std::borrow::Cow;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Library {
    Requests,
    Httpx,
}

impl Library {
    fn module(self) -> &'static str {
        match self {
            Library::Requests => "requests",
            Library::Httpx => "httpx",
        }
    }
}

const PYTHON: Syntax = Syntax {
    indent: "    ",
    null: "None",
    true_lit: "True",
    false_lit: "False",
    object_open: "{",
    object_close: "}",
    empty_object: "{}",
    array_open: "[",
    array_close: "]",
    key_sep: ": ",
    trailing_comma: true,
    string: lit::py,
    key: lit::py,
};

/// requests / HTTPX. JSON bodies use `json=` with a dict literal, forms `data=` (a list of
/// tuples / dict of lists when names repeat), text `data=`/`content=` (requests needs bytes for
/// non-ASCII text, since `http.client` encodes `str` bodies as Latin-1), binary bodies
/// `base64.b64decode`. Non-ASCII header values are passed as UTF-8 `bytes` (requests would
/// encode a `str` as Latin-1, HTTPX as ASCII). Both clients upper-case the method, which a
/// note points out for mixed-case custom methods. `Accept-Encoding` is dropped: both clients
/// negotiate and decode it.
pub(super) fn generate(p: &Prepared<'_>, lib: Library) -> String {
    let mut out = String::new();
    if matches!(p.body, Body::Binary(_)) {
        out.push_str("import base64\n\n");
    }
    out.push_str(&format!(
        "import {}\n\nurl = {}\n",
        lib.module(),
        lit::py(p.url)
    ));

    let merged = p.merged_headers();
    if !merged.is_empty() {
        out.push_str("headers = {\n");
        for (name, value) in &merged {
            let encode = if value.is_ascii() { "" } else { ".encode()" };
            out.push_str(&format!(
                "    {}: {}{encode},\n",
                lit::py(name),
                lit::py(value)
            ));
        }
        out.push_str("}\n");
    }

    let body_kwarg = match &p.body {
        Body::None => None,
        Body::Json { value, .. } => {
            out.push_str(&format!("payload = {}\n", json::render(value, &PYTHON, "")));
            Some("json")
        }
        Body::Form { fields, .. } => {
            if lib == Library::Requests || !has_duplicate_names(fields) {
                push_form_payload(&mut out, fields);
            } else {
                // HTTPX takes repeated names as a list value.
                let mut grouped: Vec<(&str, Vec<&str>)> = Vec::new();
                let mut index: HashMap<&str, usize> = HashMap::with_capacity(fields.len());
                for f in fields {
                    match index.get(f.name.as_str()) {
                        Some(&i) => grouped[i].1.push(&f.value),
                        None => {
                            index.insert(&f.name, grouped.len());
                            grouped.push((&f.name, vec![&f.value]));
                        }
                    }
                }
                out.push_str("payload = {\n");
                for (name, values) in grouped {
                    let rendered: Vec<String> = values.iter().map(|v| lit::py(v)).collect();
                    let value = if rendered.len() == 1 {
                        rendered.concat()
                    } else {
                        format!("[{}]", rendered.join(", "))
                    };
                    out.push_str(&format!("    {}: {value},\n", lit::py(name)));
                }
                out.push_str("}\n");
            }
            Some("data")
        }
        Body::Text(text) => {
            let encode = if lib == Library::Requests && !text.is_ascii() {
                ".encode()"
            } else {
                ""
            };
            out.push_str(&format!("payload = {}{encode}\n", lit::py_text(text)));
            Some(if lib == Library::Requests {
                "data"
            } else {
                "content"
            })
        }
        Body::Binary(bytes) => {
            out.push_str(&format!(
                "payload = base64.b64decode({})\n",
                lit::py(&base64(bytes))
            ));
            Some(if lib == Library::Requests {
                "data"
            } else {
                "content"
            })
        }
    };

    let shortcut = matches!(p.method, "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS")
        // HTTPX's shortcut functions for these methods don't accept a body.
        && !(lib == Library::Httpx
            && body_kwarg.is_some()
            && matches!(p.method, "GET" | "HEAD" | "OPTIONS" | "DELETE"));
    let mut args = Vec::new();
    let call = if shortcut {
        format!("{}.{}", lib.module(), p.method.to_ascii_lowercase())
    } else {
        args.push(lit::py(p.method));
        format!("{}.request", lib.module())
    };
    args.push("url".to_string());
    if !merged.is_empty() {
        args.push("headers=headers".to_string());
    }
    if let Some(kwarg) = body_kwarg {
        args.push(format!("{kwarg}=payload"));
    }
    out.push('\n');
    if p.method.chars().any(|c| c.is_ascii_lowercase()) {
        out.push_str(&super::note_line(
            "# ",
            &format!(
                "{} upper-cases the method, so this sends {}.",
                lib.module(),
                p.method.to_ascii_uppercase()
            ),
        ));
    }
    out.push_str(&format!(
        "response = {call}({})\n\nprint(response.status_code)\nprint(response.text)",
        args.join(", ")
    ));
    out
}

/// `payload = {...}` for a form body, or a list of `(name, value)` tuples when names repeat
/// (both `requests` and `urllib.parse.urlencode` take either, keeping the order).
fn push_form_payload(out: &mut String, fields: &[FormField<'_>]) {
    let (open, close) = if has_duplicate_names(fields) {
        ("[", "]")
    } else {
        ("{", "}")
    };
    out.push_str(&format!("payload = {open}\n"));
    for f in fields {
        let (name, value) = (lit::py(&f.name), lit::py(&f.value));
        if open == "[" {
            out.push_str(&format!("    ({name}, {value}),\n"));
        } else {
            out.push_str(&format!("    {name}: {value},\n"));
        }
    }
    out.push_str(&format!("{close}\n"));
}

/// `urllib.request`, from the standard library: runs on any Python 3 with nothing installed.
/// The body is passed as bytes: JSON through `json.dumps` of a dict literal, forms through
/// `urllib.parse.urlencode`, text as UTF-8 and binary bodies through `base64.b64decode`.
/// Non-ASCII header values are passed as UTF-8 `bytes` (`http.client` would encode a `str` as
/// Latin-1), and the method is always given, so custom methods keep their case. `urlopen`
/// raises 4xx and 5xx responses as `HTTPError`, which is itself a response; the snippet catches
/// it and prints it like any other. `Accept-Encoding` is dropped: urllib doesn't decode
/// compressed responses.
///
/// Notes cover what urllib changes: header names go out title-cased (`Request` capitalises
/// them and `urlopen` title-cases them, so `x-api-key` is sent as `X-Api-Key`), and a request
/// with a body but no `Content-Type` gets `application/x-www-form-urlencoded`. Bytes
/// `http.client` can't put in a request line (spaces, control characters, non-ASCII) are
/// percent-encoded in the URL.
pub(super) fn urllib(p: &Prepared<'_>) -> String {
    let mut out = String::new();
    match p.body {
        Body::Binary(_) => out.push_str("import base64\n"),
        Body::Json { .. } => out.push_str("import json\n"),
        _ => {}
    }
    out.push_str("import urllib.error\n");
    if matches!(p.body, Body::Form { .. }) {
        out.push_str("import urllib.parse\n");
    }
    out.push_str(&format!(
        "import urllib.request\n\nurl = {}\n",
        lit::py(&request_line_safe(p.url))
    ));

    let merged = p.merged_headers();
    if !merged.is_empty() {
        out.push_str("headers = {\n");
        for (name, value) in &merged {
            let encode = if value.is_ascii() { "" } else { ".encode()" };
            out.push_str(&format!(
                "    {}: {}{encode},\n",
                lit::py(name),
                lit::py(value)
            ));
        }
        out.push_str("}\n");
    }

    match &p.body {
        Body::None => {}
        Body::Json { value, .. } => {
            out.push_str(&format!("payload = {}\n", json::render(value, &PYTHON, "")));
            out.push_str("data = json.dumps(payload).encode()\n");
        }
        Body::Form { fields, .. } => {
            push_form_payload(&mut out, fields);
            out.push_str("data = urllib.parse.urlencode(payload).encode()\n");
        }
        Body::Text(text) => {
            out.push_str(&format!("data = {}.encode()\n", lit::py_text(text)));
        }
        Body::Binary(bytes) => {
            out.push_str(&format!(
                "data = base64.b64decode({})\n",
                lit::py(&base64(bytes))
            ));
        }
    }

    out.push('\n');
    let renamed: Vec<String> = merged
        .iter()
        .filter_map(|(name, _)| {
            let sent = title_case(name);
            (sent != *name).then(|| format!("{name} as {sent}"))
        })
        .collect();
    if !renamed.is_empty() {
        let renamed: Vec<&str> = renamed.iter().map(String::as_str).collect();
        out.push_str(&super::note_line(
            "# ",
            &format!(
                "urllib title-cases header names, so this sends {}.",
                super::join_names(&renamed)
            ),
        ));
    }
    if !p.body.is_none() && p.content_type().is_none() {
        out.push_str(&super::note_line(
            "# ",
            "urllib adds Content-Type: application/x-www-form-urlencoded to a request with a body and no Content-Type.",
        ));
    }
    let mut args = vec!["url".to_string()];
    if !p.body.is_none() {
        args.push("data=data".into());
    }
    if !merged.is_empty() {
        args.push("headers=headers".into());
    }
    args.push(format!("method={}", lit::py(p.method)));
    out.push_str(&format!(
        "request = urllib.request.Request({})\n\
         try:\n    response = urllib.request.urlopen(request)\n\
         except urllib.error.HTTPError as error:  # raised for 4xx and 5xx responses\n    \
         response = error\n\n\
         print(response.status)\n\
         print(response.read().decode(errors=\"replace\"))",
        args.join(", ")
    ));
    out
}

/// A header name as urllib sends it: Python's `str.title()`, which upper-cases each letter
/// that follows a non-letter and lower-cases the rest (header names are ASCII tokens).
fn title_case(name: &str) -> String {
    let mut after_letter = false;
    name.chars()
        .map(|c| {
            let out = if after_letter {
                c.to_ascii_lowercase()
            } else {
                c.to_ascii_uppercase()
            };
            after_letter = c.is_ascii_alphabetic();
            out
        })
        .collect()
}

/// The URL with the bytes `http.client` refuses in a request line (spaces, control characters
/// and anything non-ASCII) percent-encoded after the authority; the rest stays verbatim.
fn request_line_safe(url: &str) -> Cow<'_, str> {
    let start = url.find("://").map_or(0, |i| {
        let rest = &url[i + 3..];
        i + 3 + rest.find(['/', '?', '#']).unwrap_or(rest.len())
    });
    let unsafe_byte = |b: u8| b <= b' ' || b >= 0x7f;
    if !url[start..].bytes().any(unsafe_byte) {
        return Cow::Borrowed(url);
    }
    let mut out = String::with_capacity(url.len() + 16);
    out.push_str(&url[..start]);
    for b in url[start..].bytes() {
        if unsafe_byte(b) {
            out.push_str(&format!("%{b:02X}"));
        } else {
            out.push(char::from(b));
        }
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_names_title_case_like_python() {
        assert_eq!(title_case("x-api-key"), "X-Api-Key");
        assert_eq!(title_case("Content-Type"), "Content-Type");
        assert_eq!(title_case("DNT"), "Dnt");
        assert_eq!(title_case("x2y_z"), "X2Y_Z");
    }

    #[test]
    fn request_line_bytes_are_percent_encoded() {
        let url = "https://example.com/a b?q=café&x={y}";
        assert_eq!(
            request_line_safe(url),
            "https://example.com/a%20b?q=caf%C3%A9&x={y}"
        );
        assert!(matches!(
            request_line_safe("https://example.com/[1]?q='\"&x={y}"),
            Cow::Borrowed(_)
        ));
    }
}
