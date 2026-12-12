// Cargo.toml:
// [dependencies]
// ureq = "3"

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let body = "plain body without a content type";
    // Hand back 4xx and 5xx responses instead of returning them as errors.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    // Note: ureq only sends GET, HEAD, POST, PUT, DELETE, CONNECT, OPTIONS, TRACE and PATCH, so this fails with MethodVersionMismatch; the reqwest target can send purge.
    let request = ureq::http::Request::builder()
        .method("purge")
        .uri("http://cache.local:8080/a/../b/[1]?x={y}")
        .header("Host", "example.com")
        .header("X-Dup", "one")
        .header("x-dup", "two")
        .header("X-Empty", "")
        .body(body)?;
    let mut response = agent.run(request)?;

    println!("{}", response.status());
    println!("{}", response.body_mut().read_to_string()?);

    Ok(())
}