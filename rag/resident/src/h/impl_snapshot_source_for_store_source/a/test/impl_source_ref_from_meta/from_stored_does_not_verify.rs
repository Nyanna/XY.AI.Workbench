use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::a::impl_source_ref_from_meta::tests::src::src;
use std::convert::From;

#[test]
fn from_stored_does_not_verify() {
    let good = EntryData::new(SharedBytes::from(vec![5u8]), src()).checksum();
    let ok = EntryData::from_stored(SharedBytes::from(vec![5u8]), src(), good);
    assert!(ok.verify().is_ok());
    let bad = EntryData::from_stored(SharedBytes::from(vec![5u8]), src(), good.wrapping_add(1));
    assert_eq!(bad.checksum(), good.wrapping_add(1));
    let err = bad.verify().unwrap_err();
    assert_eq!(err.stored, good.wrapping_add(1));
    assert_eq!(err.computed, good);
}
