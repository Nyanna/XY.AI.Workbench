use crate::a::advice::Advice;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::call_index::CallIndex;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::recording_advisor::RecordingAdvisor;
use std::clone::Clone;
use std::vec::Vec;

impl RecordingAdvisor {
    pub(crate) fn calls(&self) -> Vec<CallIndex> {
        self.calls.lock().unwrap().clone()
    }
}
