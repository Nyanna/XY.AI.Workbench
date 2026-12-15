use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_communication::LogCommunication;
use std::collections::BTreeSet;
use std::sync::Mutex;

pub(crate) struct MockReadback {
    pub(crate) log: LogCommunication,
    pub(crate) failing: Mutex<BTreeSet<u64>>,
}
