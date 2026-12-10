use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use crate::e::compute_checksum::compute_checksum;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::a::impl_source_ref_from_meta::tests::src::src;
use std::convert::From;

#[test]
fn entry_new_is_consistent() {
    let e = EntryData::new(SharedBytes::from(vec![1u8, 2, 3]), src());
    assert_eq!(e.checksum(), compute_checksum(&[1, 2, 3], &src()));
    assert!(e.verify().is_ok());
}
