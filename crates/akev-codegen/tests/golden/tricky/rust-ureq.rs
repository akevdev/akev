// Cargo.toml:
// [dependencies]
// ureq = "3"

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let body = r#"Line 1: it's "quoted" and 'single'
Line 2: $HOME ${HOME} `whoami` $(id) %PATH% 100% #{x} #@y !!
	Tabbed: back\slash \n \\ """ ''' ``` --%
Unicode: héllo — 日本語 🚀 ‘smart’ “quotes”
'@ at line start, and a trailing backslash \"#;
    // Hand back 4xx and 5xx responses instead of returning them as errors.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .patch("https://example.com/api/notes/1?q=a%20b&x=$y&z='%22")
        .header("Content-Type", "text/plain; charset=utf-8")
        .header("X-Quote", "it's \"quoted\" `cmd` $HOME %PATH% \\back\\")
        .header("X-Unicode", "héllo 日本 ✓".as_bytes())
        .header("X-Eq", "=starts-with-equals")
        .send(body)?;

    println!("{}", response.status());
    println!("{}", response.body_mut().read_to_string()?);

    Ok(())
}