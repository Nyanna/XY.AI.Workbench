use crate::b::advice_target::AdviceTarget;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mock_index_index::MockIndexIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::recording_advisor::RecordingAdvisor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::slot_with::slot_with;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn residency(
    index: Arc<MockIndexIndex>,
    advisor: &Arc<RecordingAdvisor>,
    idle_after: Duration,
) -> IndexResidency {
    let advisor: Arc<dyn AdviceTarget> = advisor.clone();
    IndexResidency::new(slot_with(Some(index)), Some(advisor), idle_after)
}
