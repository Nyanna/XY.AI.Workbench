use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use std::clone::Clone;
use std::sync::Arc;

impl EnvCommunication {
    pub(crate) fn batch(&self) -> Arc<Manifest> {
        Arc::clone(self.manifests.last().unwrap())
    }
}
