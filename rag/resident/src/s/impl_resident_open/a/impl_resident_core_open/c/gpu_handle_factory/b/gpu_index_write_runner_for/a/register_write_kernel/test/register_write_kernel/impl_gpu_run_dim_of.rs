use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::gpu_run::GpuRun;
use std::fs::read_to_string;

impl GpuRun {
    pub(crate) fn dim_of(&self, _len: usize) -> usize {
        read_to_string(self.dir.join("dim")).unwrap().trim().parse().unwrap()
    }
}
