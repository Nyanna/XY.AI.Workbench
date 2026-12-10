#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_communication_slot_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use std::clone::Clone;
use std::sync::Arc;

impl EnvCommunication {
    pub(crate) fn batch(&self) -> Arc<Manifest> {
        Arc::clone(self.manifests.last().unwrap())
    }
}
