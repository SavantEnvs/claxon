#![no_main]
use claxon::{FlacReader, FlacReaderOptions};
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

// Metadata-only path with Vorbis comments: vendor string, tag iteration and lookup.
fuzz_target!(|data: &[u8]| {
    let options = FlacReaderOptions { metadata_only: true, read_vorbis_comment: true };
    let reader = match FlacReader::new_ext(Cursor::new(data), options) {
        Ok(r) => r,
        Err(..) => return,
    };
    let info = reader.streaminfo();
    let _ = (info.sample_rate, info.channels, info.bits_per_sample, info.samples);
    let _ = reader.vendor();
    for (name, value) in reader.tags() {
        assert!(name.len() + value.len() <= data.len());
    }
    for v in reader.get_tag("ARTIST") {
        assert!(v.len() <= data.len());
    }
});
