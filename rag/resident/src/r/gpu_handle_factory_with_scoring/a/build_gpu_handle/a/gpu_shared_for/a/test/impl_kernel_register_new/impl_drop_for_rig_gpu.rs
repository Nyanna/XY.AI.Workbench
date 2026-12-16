use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_gpu::RigGpu;
use std::fs::remove_dir_all;
use std::ops::Drop;

impl<const DIM: usize> Drop for RigGpu<DIM> {
    fn drop(&mut self) {
            let _ = remove_dir_all(&self.dir);
        }
}
