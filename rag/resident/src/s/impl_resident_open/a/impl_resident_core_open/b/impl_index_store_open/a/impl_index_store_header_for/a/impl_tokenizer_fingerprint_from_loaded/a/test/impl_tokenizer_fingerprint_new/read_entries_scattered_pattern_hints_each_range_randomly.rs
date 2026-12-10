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
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use tokio::runtime::Builder;
use tokio::test;

#[tokio::test]
async fn read_entries_scattered_pattern_hints_each_range_randomly() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let m = residency(Arc::new(MockIndexIndex::new(&[1, 2])), &advisor, Duration::ZERO);
    let entries = [
        (EntryId(1), Some(br(1, 1, 0, 10))),
        (EntryId(2), Some(br(2, 1, 1000, 10))),
        (EntryId(3), None),
        (EntryId(2), Some(br(2, 1, 1000, 10))),
    ];
    let out = m.read_entries(&entries).await.unwrap();
    assert_eq!(out.len(), 4);
    assert_eq!(
        advisor.calls(), vec![(0, 10, Advice::Random), (1000, 10, Advice::Random)]
    );
    assert_eq!(m.mark_idle_cold(Instant::now()), 2);
}
