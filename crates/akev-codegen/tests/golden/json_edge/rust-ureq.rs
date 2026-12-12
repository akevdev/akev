// Cargo.toml:
// [dependencies]
// ureq = "3"

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let body = r#"{
  "__proto__": {"polluted": true},
  "0": "zero",
  "big": 9007199254740993,
  "text": "line\nbreak \"q\" $x #{y} \u00e9",
  "empty": [],
  "nested": [[1, 2], {"a": null}],
  "neg": -1.5e-7
}"#;
    // Hand back 4xx and 5xx responses instead of returning them as errors.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let mut response = agent
        .post("https://example.com/graphql")
        .header("Content-Type", "application/json; charset=utf-8")
        .send(body)?;

    println!("{}", response.status());
    println!("{}", response.body_mut().read_to_string()?);

    Ok(())
}