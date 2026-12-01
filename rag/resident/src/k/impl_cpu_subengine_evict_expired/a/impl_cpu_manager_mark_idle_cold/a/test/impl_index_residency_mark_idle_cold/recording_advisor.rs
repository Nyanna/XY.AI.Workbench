use crate::a::advice::Advice;
#[cfg(test)]
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_manager_mark_idle_cold::a::impl_index_residency_mark_idle_cold::tests::call_index::CallIndex;
use std::default::Default;
use std::sync::Mutex;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct RecordingAdvisor {
    pub(crate) calls: Mutex<Vec<CallIndex>>,
    pub(crate) fail: bool,
}
