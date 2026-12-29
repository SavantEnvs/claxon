// Known-answer tests: decode committed FLAC samples and assert exact values.
use std::path::PathBuf;

fn sample(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testsamples").join(name)
}

fn decode(name: &str) -> (claxon::metadata::StreamInfo, Vec<i32>) {
    let mut r = claxon::FlacReader::open(sample(name)).expect("open");
    let info = r.streaminfo();
    let s: Vec<i32> = r.samples().map(|s| s.expect("sample")).collect();
    (info, s)
}

fn checksum(s: &[i32]) -> i64 {
    s.iter().enumerate().map(|(i, &v)| (i as i64 + 1) * v as i64).sum()
}

#[test]
fn wasted_bits() {
    let (info, s) = decode("wasted_bits.flac");
    assert_eq!(info.sample_rate, 44100);
    assert_eq!(info.channels, 1);
    assert_eq!(info.bits_per_sample, 16);
    assert_eq!(info.samples, Some(4410));
    assert_eq!(s.len(), 4410usize);
    assert_eq!(checksum(&s), -2272905472);
}

#[test]
fn non_subset() {
    let (info, s) = decode("non_subset.flac");
    assert_eq!(info.sample_rate, 44100);
    assert_eq!(info.channels, 2);
    assert_eq!(info.bits_per_sample, 24);
    assert_eq!(info.samples, Some(4096));
    assert_eq!(s.len(), 8192);
    assert_eq!(checksum(&s), 350206659425);
}

#[test]
fn tags() {
    let r = claxon::FlacReader::open(sample("repeated_vorbis_comment.flac")).expect("open");
    let tags: Vec<(String, String)> = r.tags().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(r.vendor(), Some("reference libFLAC 1.3.2 20170101"));
    assert_eq!(tags, vec![("FOO".to_string(), "bar".to_string()), ("FOO".to_string(), "baz".to_string())]);
}

#[test]
fn garbage_is_rejected() {
    assert!(claxon::FlacReader::new(std::io::Cursor::new(&b"not a flac stream"[..])).is_err());
}
