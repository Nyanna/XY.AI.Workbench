use crate::a::access_method::AccessMethod;
use crate::a::advice::Advice;
use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::b::index_error::IndexError;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::owned_owned::ownedOwned;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::residency::residency;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;
use std::time::Duration;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn auto_range_lookup_error_reads_without_hint() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let mut index = MockIndexIndex::new(&[1]);
    index.methods = vec![AccessMethod::Range];
    index.ranges = Err(IndexError::Backend("boom".to_string()));
    let m = residency(Arc::new(index), &advisor, Duration::ZERO);
    assert_eq!(m.read_entries_auto(& [EntryId(1)]). await, Ok(vec![ownedOwned(1)]));
    assert!(advisor.calls().is_empty());
}
