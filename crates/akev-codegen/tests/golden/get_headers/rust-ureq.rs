// Cargo.toml:
// [dependencies]
// ureq = "3"

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Hand back 4xx and 5xx responses instead of returning them as errors.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .get("https://api.example.com/v1/items?page=2&sort=-created")
        .header("Accept", "application/json")
        .header("Authorization", "Bearer eyJhbGciOiJIUzI1NiJ9.e30.abc")
        .header("User-Agent", "Akev/1.0")
        .header("X-Request-Id", "42")
        .call()?;

    println!("{}", response.status());
    println!("{}", response.body_mut().read_to_string()?);

    Ok(())
}