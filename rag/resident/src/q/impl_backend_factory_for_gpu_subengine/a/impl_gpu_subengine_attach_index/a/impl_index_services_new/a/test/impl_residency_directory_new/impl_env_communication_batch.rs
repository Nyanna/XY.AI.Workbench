#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_residency_directory_new::tests::env_communication::EnvCommunication;
use crate::i::manifest::Manifest;
use std::clone::Clone;
use std::sync::Arc;

impl EnvCommunication {
    pub(crate) fn batch(&self) -> Arc<Manifest> {
        Arc::clone(self.manifests.last().unwrap())
    }
}
