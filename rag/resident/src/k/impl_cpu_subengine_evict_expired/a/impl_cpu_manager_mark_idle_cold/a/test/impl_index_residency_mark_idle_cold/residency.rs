use crate::b::advice_target::AdviceTarget;
use crate::g::index_residency::IndexResidency;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::mock_index_index::MockIndexIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::recording_advisor::RecordingAdvisor;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::slot_with::slot_with;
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
