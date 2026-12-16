use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::module_owner_gpu::ModuleOwnerGpu;
use cudarc::driver::result::module::unload;
use std::ops::Drop;

impl Drop for ModuleOwnerGpu {
    fn drop(&mut self) {
            if self.ctx.bind_to_thread().is_ok() {
                let _ = unsafe { unload(self.raw) };
            }
        }
}
