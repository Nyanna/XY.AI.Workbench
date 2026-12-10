use crate::a::advice::Advice;
use crate::b::byte_range::ByteRange;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::br_::br;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::residency::residency;
use std::default::Default;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn secure_residency_hints_and_ignores_empty() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let m = residency(Arc::new(MockIndexIndex::new(&[])), &advisor, Duration::ZERO);
    m.secure_residency(br(0, 1, 8, 16));
    m.secure_residency(br(0, 0, 8, 0));
    assert_eq!(advisor.calls(), vec![(8, 16, Advice::WillNeed)]);
}
