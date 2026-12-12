// Cargo.toml:
// [dependencies]
// ureq = "3"

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let body = r#"{"name":"Ann O'Neil","age":34,"admin":false,"tags":["a","b"],"address":{"city":"Zürich","zip":null},"score":9.5,"meta":{}}"#;
    // Hand back 4xx and 5xx responses instead of returning them as errors.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .post("https://api.example.com/v1/users")
        .header("Content-Type", "application/json")
        .header("Accept", "application/json")
        .send(body)?;

    println!("{}", response.status());
    println!("{}", response.body_mut().read_to_string()?);

    Ok(())
}