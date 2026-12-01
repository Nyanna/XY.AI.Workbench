use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use std::default::Default;

#[test]
fn reversed_range_and_empty_inputs_are_valid() {
    let s = SourceRef::new("", 10, 2);
    let e = EntryData::new(SharedBytes::default(), s);
    assert!(e.verify().is_ok());
}
