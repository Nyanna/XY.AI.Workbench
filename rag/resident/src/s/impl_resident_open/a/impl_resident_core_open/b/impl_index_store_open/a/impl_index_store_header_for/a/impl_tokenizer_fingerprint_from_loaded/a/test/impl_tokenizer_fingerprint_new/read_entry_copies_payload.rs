use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::owned_owned::ownedOwned;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::slot_with::slot_with;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entry_copies_payload() {
    let m = IndexResidency::new(
        slot_with(Some(Arc::new(MockIndexIndex::new(&[3])))),
        None,
        Duration::ZERO,
    );
    assert_eq!(m.read_entry(EntryId(3), None). await, Ok(ownedOwned(3)));
}
