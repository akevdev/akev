//! Rust targets: reqwest (async, tokio) and ureq (blocking).

use crate::lit;
use crate::prepare::{Body, Prepared};
use std::borrow::Cow;

/// rustfmt's `fn_call_width`: wider argument lists are laid out one per line.
const FN_CALL_WIDTH: usize = 60;

/// Display width as rustfmt measures it (East Asian wide characters count double).
fn display_width(s: &str) -> usize {
    s.chars()
        .map(|c| match c as u32 {
            0x1100..=0x115F
            | 0x2E80..=0x303E
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
            | 0x1F300..=0x1F64F
            | 0x1F900..=0x1F9FF
            | 0x20000..=0x3FFFD => 2,
            _ => 1,
        })
        .sum()
}

/// rustfmt's `chain_width`: shorter chains stay on one line.
const CHAIN_WIDTH: usize = 60;

/// One `.method(args)` link of the request builder chain, formatted like rustfmt.
fn push_call(out: &mut String, method: &str, args: &[String]) {
    let inline = args.join(", ");
    if args.len() > 1 && display_width(&inline) > FN_CALL_WIDTH {
        out.push_str(&format!("        .{method}(\n"));
        for arg in args {
            out.push_str(&format!("            {arg},\n"));
        }
        out.push_str("        )\n");
    } else {
        out.push_str(&format!("        .{method}({inline})\n"));
    }
}

/// `let response = client…send().await?;`, on one line when rustfmt would keep it there.
fn push_request_chain(out: &mut String, calls: &[(String, Vec<String>)]) {
    let mut one_line = String::from("client");
    for (method, args) in calls {
        one_line.push_str(&format!(".{method}({})", args.join(", ")));
    }
    one_line.push_str(".send().await?");
    if display_width(&one_line) < CHAIN_WIDTH {
        out.push_str(&format!("    let response = {one_line};\n"));
        return;
    }
    out.push_str("    let response = client\n");
    for (method, args) in calls {
        push_call(out, method, args);
    }
    out.push_str("        .send()\n        .await?;\n");
}

/// `let {binding} = {root}.a(…).b(…)?;`, laid out like rustfmt: on one line when the chain is
/// narrower than [`CHAIN_WIDTH`], one call per line otherwise. The last call carries the `?`.
fn push_try_chain(out: &mut String, binding: &str, root: &str, calls: &[(String, Vec<String>)]) {
    let mut one_line = root.to_string();
    for (method, args) in calls {
        one_line.push_str(&format!(".{method}({})", args.join(", ")));
    }
    one_line.push('?');
    if display_width(&one_line) < CHAIN_WIDTH {
        out.push_str(&format!("    let {binding} = {one_line};\n"));
        return;
    }
    out.push_str(&format!("    let {binding} = {root}\n"));
    for (method, args) in calls {
        push_call(out, method, args);
    }
    out.pop();
    out.push_str("?;\n");
}

/// A header value argument: a string literal, or its bytes when it isn't ASCII. Since http
/// 1.6, `HeaderValue::try_from(&str)` accepts visible ASCII only (reqwest and ureq both convert
/// through it); `&[u8]` goes through `HeaderValue::from_bytes`, which sends UTF-8 as is.
fn header_value(value: &str) -> String {
    if value.is_ascii() {
        lit::rust(value)
    } else {
        format!("{}.as_bytes()", lit::rust(value))
    }
}

/// The body variable both Rust targets declare: a byte-string literal for binary bodies, a
/// (raw) string otherwise.
fn push_body(out: &mut String, body: &Body<'_>) {
    match body {
        Body::None => {}
        Body::Binary(bytes) => {
            out.push_str(&format!(
                "    let body: &[u8] = {};\n",
                lit::rust_bytes(bytes)
            ));
        }
        body => {
            out.push_str(&format!(
                "    let body = {};\n",
                lit::rust_text(body.text().unwrap_or_default())
            ));
        }
    }
}

/// reqwest with tokio. Text bodies use raw strings where possible; binary bodies are byte
/// string literals (no extra dependency). `Accept-Encoding` is dropped: reqwest only decodes
/// responses with its compression features enabled.
pub(super) fn generate(p: &Prepared<'_>) -> String {
    let mut out = String::from(
        "// Cargo.toml:\n// [dependencies]\n// reqwest = \"0.13\"\n\
         // tokio = { version = \"1\", features = [\"full\"] }\n\n\
         #[tokio::main]\nasync fn main() -> Result<(), Box<dyn std::error::Error>> {\n",
    );
    push_body(&mut out, &p.body);
    out.push_str("    let client = reqwest::Client::new();\n");
    let url = lit::rust(p.url);
    let mut calls: Vec<(String, Vec<String>)> = Vec::with_capacity(p.headers.len() + 2);
    match p.method {
        "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" => {
            calls.push((p.method.to_ascii_lowercase(), vec![url]));
        }
        "OPTIONS" | "CONNECT" | "TRACE" => {
            calls.push((
                "request".into(),
                vec![format!("reqwest::Method::{}", p.method), url],
            ));
        }
        other => {
            let method = format!(
                "reqwest::Method::from_bytes({})?",
                lit::rust_bytes(other.as_bytes())
            );
            calls.push(("request".into(), vec![method, url]));
        }
    }
    for &(name, value) in &p.headers {
        calls.push(("header".into(), vec![lit::rust(name), header_value(value)]));
    }
    if !p.body.is_none() {
        calls.push(("body".into(), vec!["body".into()]));
    }
    push_request_chain(&mut out, &calls);
    out.push_str(
        "\n\x20   println!(\"{}\", response.status());\n\
         \x20   println!(\"{}\", response.text().await?);\n\n\
         \x20   Ok(())\n}",
    );
    out
}

/// ureq 3 (blocking): fits in a plain `fn main()`. Standard methods use the agent's method
/// builders (`force_send_body()` when GET, HEAD, DELETE, OPTIONS, TRACE or CONNECT carry a
/// body). ureq refuses every other method (`MethodVersionMismatch`, before anything is sent):
/// the snippet still builds the request with it, through `http::Request` and `Agent::run`, and
/// a note says so. The agent hands back 4xx and 5xx responses instead of turning them into
/// errors, like the other targets. `Accept-Encoding` is dropped: ureq negotiates gzip itself
/// and decodes it. URL bytes that `http::Uri` rejects are percent-encoded
/// ([`uri_safe`]); everything else is sent as captured.
pub(super) fn ureq(p: &Prepared<'_>) -> String {
    let mut out = String::from(
        "// Cargo.toml:\n// [dependencies]\n// ureq = \"3\"\n\n\
         fn main() -> Result<(), Box<dyn std::error::Error>> {\n",
    );
    push_body(&mut out, &p.body);
    out.push_str(
        "    // Hand back 4xx and 5xx responses instead of returning them as errors.\n\
         \x20   let agent: ureq::Agent = ureq::Agent::config_builder()\n\
         \x20       .http_status_as_error(false)\n\
         \x20       .build()\n\
         \x20       .into();\n",
    );
    let url = lit::rust(&uri_safe(p.url));
    let headers = p.headers.iter().map(|&(name, value)| {
        (
            "header".to_string(),
            vec![lit::rust(name), header_value(value)],
        )
    });
    let has_body = !p.body.is_none();
    let typed = match p.method {
        "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS" | "TRACE" | "CONNECT" => {
            Some(p.method.to_ascii_lowercase())
        }
        _ => None,
    };
    if let Some(method) = typed {
        let mut calls = vec![(method, vec![url])];
        calls.extend(headers);
        if has_body {
            if !matches!(p.method, "POST" | "PUT" | "PATCH") {
                calls.push(("force_send_body".into(), Vec::new()));
            }
            calls.push(("send".into(), vec!["body".into()]));
        } else {
            calls.push(("call".into(), Vec::new()));
        }
        push_try_chain(&mut out, "mut response", "agent", &calls);
    } else {
        let mut calls = vec![
            ("method".to_string(), vec![lit::rust(p.method)]),
            ("uri".to_string(), vec![url]),
        ];
        calls.extend(headers);
        let body = if has_body { "body" } else { "()" };
        calls.push(("body".into(), vec![body.into()]));
        out.push_str(&super::note_line(
            "    // ",
            &format!(
                "ureq only sends GET, HEAD, POST, PUT, DELETE, CONNECT, OPTIONS, TRACE and PATCH, so this fails with MethodVersionMismatch; the reqwest target can send {}.",
                p.method
            ),
        ));
        push_try_chain(
            &mut out,
            "request",
            "ureq::http::Request::builder()",
            &calls,
        );
        out.push_str("    let mut response = agent.run(request)?;\n");
    }
    out.push_str(
        "\n\x20   println!(\"{}\", response.status());\n\
         \x20   println!(\"{}\", response.body_mut().read_to_string()?);\n\n\
         \x20   Ok(())\n}",
    );
    out
}

/// The URL with the bytes `http::Uri` (which ureq parses it with) rejects percent-encoded:
/// spaces, control characters, `<`, `>` and `` ` `` in the path, and spaces, control
/// characters, `"`, `<` and `>` in the query. Everything else, non-ASCII included, is kept.
fn uri_safe(url: &str) -> Cow<'_, str> {
    let start = url.find("://").map_or(0, |i| {
        let rest = &url[i + 3..];
        i + 3 + rest.find(['/', '?', '#']).unwrap_or(rest.len())
    });
    let tail = &url[start..];
    let end = tail.find('#').unwrap_or(tail.len());
    let query = tail[..end].find('?').unwrap_or(end);
    let rejected = |i: usize, b: u8| {
        b <= b' '
            || b == 0x7f
            || matches!(b, b'<' | b'>')
            || (i < query && b == b'`')
            || (i > query && b == b'"')
    };
    let bytes = &tail.as_bytes()[..end];
    if !bytes.iter().enumerate().any(|(i, &b)| rejected(i, b)) {
        return Cow::Borrowed(url);
    }
    let mut out = String::with_capacity(url.len() + 16);
    out.push_str(&url[..start]);
    for (i, ch) in tail[..end].char_indices() {
        let b = tail.as_bytes()[i];
        if ch.is_ascii() && rejected(i, b) {
            out.push_str(&format!("%{b:02X}"));
        } else {
            out.push(ch);
        }
    }
    out.push_str(&tail[end..]);
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_safe_encodes_only_what_http_rejects() {
        assert!(matches!(
            uri_safe("http://cache.local:8080/a/../b/[1]?x={y}"),
            Cow::Borrowed(_)
        ));
        assert_eq!(
            uri_safe("https://example.com/a b`c?q='\"&t=`<é>#frag \""),
            "https://example.com/a%20b%60c?q='%22&t=`%3Cé%3E#frag \""
        );
    }
}
