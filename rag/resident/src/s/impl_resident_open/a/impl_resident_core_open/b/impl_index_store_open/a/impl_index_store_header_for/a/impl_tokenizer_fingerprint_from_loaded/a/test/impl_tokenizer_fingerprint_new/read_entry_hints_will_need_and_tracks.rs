use crate::a::advice::Advice;
use crate::b::byte_range::ByteRange;
use crate::a::entry_id::EntryId;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::a::owned_payload::OwnedPayload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
use crate::a::residency_error_index::ResidencyErrorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::br_::br;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::residency::residency;
use std::default::Default;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entry_hints_will_need_and_tracks() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let m = residency(Arc::new(MockIndexIndex::new(&[3])), &advisor, Duration::ZERO);
    m.read_entry(EntryId(3), Some(br(3, 1, 64, 32))).await.unwrap();
    assert_eq!(advisor.calls(), vec![(64, 32, Advice::WillNeed)]);
    assert_eq!(m.mark_idle_cold(Instant::now()), 1);
    assert_eq!(advisor.calls() [1], (64, 32, Advice::Cold));
}
