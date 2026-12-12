// Cargo.toml:
// [dependencies]
// ureq = "3"

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let body = "user=ann%40example.com&password=p%40ss+w0rd%21&remember=on";
    // Hand back 4xx and 5xx responses instead of returning them as errors.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .post("https://example.com/login")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("Cookie", "session=abc123; theme=dark")
        .header("Origin", "https://example.com")
        .send(body)?;

    println!("{}", response.status());
    println!("{}", response.body_mut().read_to_string()?);

    Ok(())
}