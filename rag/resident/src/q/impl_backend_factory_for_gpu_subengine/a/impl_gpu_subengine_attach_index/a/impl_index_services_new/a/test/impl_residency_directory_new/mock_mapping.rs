#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::log_communication::LogCommunication;
use crate::j::mapping_snapshot::MappingSnapshot;
use std::sync::Mutex;

pub(crate) struct MockMapping {
    pub(crate) snap: Mutex<MappingSnapshot>,
    pub(crate) log: LogCommunication,
}
