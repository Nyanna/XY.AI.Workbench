use crate::a::advice::Advice;
use crate::b::byte_range::ByteRange;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::recording_advisor::RecordingAdvisor;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::br_::br;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::residency::residency;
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
