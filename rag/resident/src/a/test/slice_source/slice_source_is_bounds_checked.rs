use crate::a::slice_source::SliceSource;
use parquet::file::reader::ChunkReader;
use parquet::file::reader::Length;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn slice_source_is_bounds_checked() {
    let source: Vec<u8> = (0..20u8).collect();
    let reader = SliceSource(&source);
    assert_eq!(reader.len(), 20);
    assert_eq!(& reader.get_bytes(5, 5).unwrap() [..], & source[5..10]);
    assert!(reader.get_bytes(15, 6).is_err());
    assert!(reader.get_bytes(u64::MAX, 1).is_err());
    assert!(reader.get_bytes(1, usize::MAX).is_err());
    assert!(reader.get_read(20).is_ok());
    assert!(reader.get_read(21).is_err());
}
