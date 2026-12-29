#![no_main]
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

// Ported from upstream fuzz/fuzzers/decode_single_block.rs: header, then the first block.
fuzz_target!(|data: &[u8]| {
    let mut reader = match claxon::FlacReader::new(Cursor::new(data)) {
        Ok(r) => r,
        Err(..) => return,
    };
    let _ = reader.blocks().read_next_or_eof(Vec::new());
});
