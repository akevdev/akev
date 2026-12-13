//! `cargo fuzz run curl_import`: a pasted cURL command (`POST /api/import/curl`), then turned
//! into a snippet for every code export target, as the Code tab does with any request.
#![no_main]

use akev_codegen::{Target, generate, parse_curl};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Ok(command) = std::str::from_utf8(data) else {
        return;
    };
    if let Ok(req) = parse_curl(command) {
        for target in Target::ALL {
            let _ = generate(target, &req);
        }
    }
});
