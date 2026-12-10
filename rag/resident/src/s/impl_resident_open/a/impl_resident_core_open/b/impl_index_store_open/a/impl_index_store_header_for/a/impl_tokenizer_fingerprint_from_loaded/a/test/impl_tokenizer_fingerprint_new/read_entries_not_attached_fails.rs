use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::slot_with::slot_with;
use std::option::Option::None;
use std::result::Result::Err;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entries_not_attached_fails() {
    let m = IndexResidency::new(slot_with(None), None, Duration::ZERO);
    assert_eq!(
        m.read_entries(& [(EntryId(1), None)]). await, Err(ResidencyErrorIndex::NotAttached)
    );
    assert_eq!(
        m.read_entries_auto(& [EntryId(1)]). await, Err(ResidencyErrorIndex::NotAttached)
    );
}
