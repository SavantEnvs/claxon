#![no_main]
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

// Ported from upstream fuzz/fuzzers/decode_full.rs: parse the stream, decode every sample.
fuzz_target!(|data: &[u8]| {
    let mut reader = match claxon::FlacReader::new(Cursor::new(data)) {
        Ok(r) => r,
        Err(..) => return,
    };
    for sample in reader.samples() {
        if sample.is_err() {
            return;
        }
    }
});
