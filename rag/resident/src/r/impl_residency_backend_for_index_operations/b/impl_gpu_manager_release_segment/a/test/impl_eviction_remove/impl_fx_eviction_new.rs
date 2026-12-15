use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use std::time::Instant;

impl FxEviction {
    pub(crate) fn new() -> FxEviction {
        FxEviction::with_origin(Instant::now())
    }
}
