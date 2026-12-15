use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use std::ops::Add;
use std::time::Duration;
use std::time::Instant;

impl FxEviction {
    pub(crate) fn at(&self, secs: u64) -> Instant {
        self.t0 + Duration::from_secs(secs)
    }
}
