// Cargo.toml:
// [dependencies]
// ureq = "3"

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let body = "--XyZ\r\nContent-Disposition: form-data; name=\"note\"\r\n\r\nhi \u{1B}[1m\"there\"\r\n--XyZ--\r\n";
    // Hand back 4xx and 5xx responses instead of returning them as errors.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .post("https://example.com/upload")
        .header("Content-Type", "multipart/form-data; boundary=XyZ")
        .send(body)?;

    println!("{}", response.status());
    println!("{}", response.body_mut().read_to_string()?);

    Ok(())
}