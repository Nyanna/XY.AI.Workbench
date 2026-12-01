use crate::a::checksum_mismatch::ChecksumMismatch;
use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::a::impl_source_ref_from_meta::tests::src::src;
use std::convert::From;

#[test]
fn mutation_requires_recompute() {
    let mut e = EntryData::new(SharedBytes::from(vec![1u8, 2]), src());
    let before = e.checksum();
    e.source.char_end += 1;
    assert!(e.verify().is_err());
    assert_eq!(e.checksum(), before);
    let after = e.recompute();
    assert_ne!(after, before);
    assert_eq!(e.checksum(), after);
    assert!(e.verify().is_ok());

    e.vector = SharedBytes::from(vec![9u8]);
    assert!(e.verify().is_err());
    e.recompute();
    assert!(e.verify().is_ok());
}
