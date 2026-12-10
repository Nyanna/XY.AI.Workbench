use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::g::index_residency::IndexResidency;
use crate::a::owned_payload::OwnedPayload;
use crate::b::payload_index::PayloadIndex;
use crate::a::residency_error_index::ResidencyErrorIndex;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::attached_index_fn::attachedIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::entry_store_with::entry_store_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::meta_of::meta_of;
use std::default::Default;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::None;
use std::result::Result::Ok;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn entry_store_serves_single_and_direct_reads() {
    let m = IndexResidency::new(attachedIndex(entry_store_with(&[4])), None, Duration::ZERO);
    let single = m.read_entry(EntryId(4), None).await.unwrap();
    assert_eq!(single.vector, vec![4u8; 8]);
    assert_eq!(&* m.read_direct(EntryId(4)).unwrap().meta, & meta_of(4) [..]);
    assert_eq!(m.read_entry(EntryId(5), None). await, Ok(OwnedPayload::default()));
}
