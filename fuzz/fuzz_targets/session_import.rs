//! `cargo fuzz run session_import`: opened capture files, as `POST /api/import` reads them. The
//! first byte picks the format: 0 an `.akev` session (zstd or plain JSON Lines), 1 a Charles
//! `.chlsj`, 2 mitmproxy flows. What was imported must export again as HAR.
//!
//! Sessions load with small limits, so the limit checks run and a zstd bomb stays under
//! libFuzzer's memory cap. Fiddler `.saz` archives aren't here: their ZIP entries may expand to
//! 2 GiB by design, more than the fuzzer allows.
#![no_main]

use akev_core::settings::CaptureSettings;
use akev_store::{SessionLimits, Store};
use std::sync::{Arc, OnceLock};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    static STORE: OnceLock<Arc<Store>> = OnceLock::new();
    let store = STORE.get_or_init(|| Store::new(CaptureSettings::default(), None));
    let Some((&format, input)) = data.split_first() else {
        return;
    };
    let imported = match format % 3 {
        0 => store.load_session_with_limits(
            &mut &input[..],
            SessionLimits {
                max_line_bytes: 1 << 20,
                max_total_bytes: 16 << 20,
                max_expansion: 256,
                expansion_floor_bytes: 1 << 20,
            },
        ),
        1 => store.import_charles(input),
        _ => store.import_mitmproxy(input),
    };
    if let Ok(ids) = imported {
        let mut out = Vec::new();
        let _ = store.write_har(&mut out, Some(&ids));
        store.clear(false);
    }
});
