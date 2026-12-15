use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::gpu_run::GpuRun;
use std::fs::read_to_string;

impl GpuRun {
    pub(crate) fn dim_of(&self, _len: usize) -> usize {
        read_to_string(self.dir.join("dim")).unwrap().trim().parse().unwrap()
    }
}
