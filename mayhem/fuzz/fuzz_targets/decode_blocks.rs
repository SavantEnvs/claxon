#![no_main]
use libfuzzer_sys::fuzz_target;
use std::io::Cursor;

// Frame decoding through the block API, recycling the buffer between blocks.
fuzz_target!(|data: &[u8]| {
    let mut reader = match claxon::FlacReader::new(Cursor::new(data)) {
        Ok(r) => r,
        Err(..) => return,
    };
    let channels = reader.streaminfo().channels as u32;
    let mut frame_reader = reader.blocks();
    let mut buffer = Vec::new();
    loop {
        match frame_reader.read_next_or_eof(buffer) {
            Ok(Some(block)) => {
                let mut sum = 0i64;
                if block.channels() == channels && block.duration() > 0 {
                    for ch in 0..block.channels() {
                        sum += block.channel(ch).iter().map(|&s| s as i64).sum::<i64>();
                    }
                }
                let _ = sum;
                buffer = block.into_buffer();
            }
            _ => return,
        }
    }
});
