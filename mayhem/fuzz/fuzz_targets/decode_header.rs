#![no_main]
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

// Ported from upstream fuzz/fuzzers/decode_header.rs: metadata parsing only.
fuzz_target!(|data: &[u8]| {
    let _ = claxon::FlacReader::new(Cursor::new(data));
});
