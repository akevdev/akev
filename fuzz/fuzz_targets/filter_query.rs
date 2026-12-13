//! `cargo fuzz run filter_query`: the Traffic filter language (`status:>=400 host:*.example.com
//! -is:websocket`…) as typed in the UI or passed to `GET /api/exchanges?filter=`, `akev tail`
//! and MCP: parsing and compiling, and completion suggestions at any cursor position. The
//! first byte picks the cursor.
#![no_main]

use akev_filter::{Filter, SuggestContext};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Some((&pos, rest)) = data.split_first() else {
        return;
    };
    let Ok(query) = std::str::from_utf8(rest) else {
        return;
    };
    let _ = Filter::parse(query);
    let cursor = usize::from(pos) % (query.len() + 1);
    let _ = akev_filter::suggest(query, cursor, &SuggestContext::default());
});
