use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::env_embedding::EnvEmbedding;
use crate::e::lane::Lane;

impl EnvEmbedding {
    pub(crate) fn lane(&self) -> Lane {
        self.lane_with(false)
    }
}
