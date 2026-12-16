use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::log_communication::LogCommunication;
use crate::j::mapping_snapshot::MappingSnapshot;
use std::sync::Mutex;

pub(crate) struct MockMapping {
    pub(crate) snap: Mutex<MappingSnapshot>,
    pub(crate) log: LogCommunication,
}
