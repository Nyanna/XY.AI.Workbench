use crate::a::copied_ranges::CopiedRanges;
use crate::c::decode_error::DecodeError;
use parquet::file::reader::ChunkReader;
use parquet::file::reader::Length;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;
use std::io::Read;

#[test]
fn copied_ranges_serve_only_copied_bytes() {
    let source: Vec<u8> = (0..100u8).collect();
    let copied = CopiedRanges::copy(&source, vec![40..50, 10..20, 15..30]).unwrap();
    assert_eq!(copied.len(), 100);
    assert_eq!(copied.parts.len(), 2);
    assert_eq!(copied.parts.iter().map(| (_, b) | b.len()).sum::< usize > (), 30);
    assert_eq!(& copied.get_bytes(12, 10).unwrap() [..], & source[12..22]);
    assert_eq!(& copied.get_bytes(20, 10).unwrap() [..], & source[20..30]);
    assert_eq!(& copied.get_bytes(40, 10).unwrap() [..], & source[40..50]);
    assert!(copied.get_bytes(25, 10).is_err());
    assert!(copied.get_bytes(35, 1).is_err());
    assert!(copied.get_bytes(0, 1).is_err());
    assert!(copied.get_bytes(95, 10).is_err());
    assert!(copied.get_bytes(u64::MAX, 2).is_err());
    assert!(copied.get_bytes(35, 0).unwrap().is_empty());
    let mut read = Vec::new();
    Read::read_to_end(&mut copied.get_read(45).unwrap(), &mut read).unwrap();
    assert_eq!(read, & source[45..50]);
    assert!(copied.get_read(60).is_err());
}
