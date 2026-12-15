use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
use std::ops::Drop;
use std::fs::remove_dir_all;

impl<const DIM: usize> Drop for RigGpu<DIM> {
    fn drop(&mut self) {
            let _ = remove_dir_all(&self.dir);
        }
}
