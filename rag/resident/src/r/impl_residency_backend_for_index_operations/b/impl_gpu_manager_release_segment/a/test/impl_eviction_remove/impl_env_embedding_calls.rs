use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::call_embedding::CallEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_launcher_embedding::MockLauncherEmbedding;
use std::clone::Clone;
use std::vec::Vec;

impl EnvEmbedding {
    pub(crate) fn calls(&self) -> Vec<CallEmbedding> {
        self.launcher.calls.lock().unwrap().clone()
    }
}
