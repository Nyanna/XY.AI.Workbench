use crate::b::byte_range::ByteRange;
use crate::g::index_residency::IndexResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::br_::br;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::residency::residency;
use std::default::Default;
use std::ops::Add;
use std::sync::Arc;
use std::thread::sleep;
use std::time::Duration;
use std::time::Instant;

#[test]
fn mark_idle_cold_refreshes_on_reuse() {
    let advisor = Arc::new(RecordingAdvisor::default());
    let m = residency(Arc::new(MockIndexIndex::new(&[])), &advisor, Duration::from_secs(10));
    m.secure_residency(br(0, 1, 0, 8));
    sleep(Duration::from_millis(20));
    let first_use = Instant::now();
    m.secure_residency(br(0, 1, 0, 8));
    assert_eq!(m.mark_idle_cold(first_use + Duration::from_secs(10)), 0);
}
