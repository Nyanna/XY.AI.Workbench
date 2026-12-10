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
use std::time::Instant;

#[test]
fn mark_idle_cold_drops_range_even_when_advisor_rejects() {
    let advisor = Arc::new(RecordingAdvisor {
        fail: true,
        ..Default::default()
    });
    let m = residency(Arc::new(MockIndexIndex::new(&[])), &advisor, Duration::ZERO);
    m.secure_residency(br(0, 1, 0, 8));
    m.secure_residency(br(0, 1, 100, 8));
    assert_eq!(m.mark_idle_cold(Instant::now()), 2);
    assert_eq!(m.mark_idle_cold(Instant::now()), 0);
}
