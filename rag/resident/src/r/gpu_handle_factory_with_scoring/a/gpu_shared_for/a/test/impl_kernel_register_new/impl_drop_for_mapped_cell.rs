use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::mapped_cell::MappedCell;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for MappedCell {
    fn drop(&mut self) {
            if self.ctx.bind_to_thread().is_ok() {
                let _ = unsafe { drv::free_host(self.host) };
            }
        }
}
