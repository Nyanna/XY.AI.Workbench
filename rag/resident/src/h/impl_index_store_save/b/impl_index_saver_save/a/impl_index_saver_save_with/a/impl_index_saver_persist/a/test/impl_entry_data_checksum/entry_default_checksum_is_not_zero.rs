use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;
use std::default::Default;

#[test]
fn entry_default_checksum_is_not_zero() {
    let e = EntryData::default();
    assert!(e.vector.is_empty());
    assert_eq!(e.source, SourceRef::default());
    assert_eq!(e.checksum(), compute_checksum(&[], &SourceRef::default()));
    assert!(e.verify().is_ok());
}
