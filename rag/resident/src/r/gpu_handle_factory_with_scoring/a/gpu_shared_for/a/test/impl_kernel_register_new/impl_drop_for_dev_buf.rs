use cudarc::driver::result::free_sync;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for DevBuf {
    fn drop(&mut self) {
            if self.ctx.bind_to_thread().is_ok() {
                let _ = unsafe { free_sync(self.ptr) };
            }
        }
}
