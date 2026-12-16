use std::fs::read_to_string;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;

impl GpuRun {
    pub(crate) fn dim_of(&self, _len: usize) -> usize {
        read_to_string(self.dir.join("dim")).unwrap().trim().parse().unwrap()
    }
}
