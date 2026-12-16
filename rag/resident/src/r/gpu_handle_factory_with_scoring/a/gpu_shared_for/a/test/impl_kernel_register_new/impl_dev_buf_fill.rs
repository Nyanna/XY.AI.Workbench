use cudarc::driver::result::memcpy_htod_sync;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use cudarc::driver::result;
use std::marker::Copy;

impl DevBuf {
    pub(crate) fn fill<T: Copy>(&self, data: &[T]) {
            self.ctx.bind_to_thread().unwrap();
            unsafe { memcpy_htod_sync(self.ptr, data) }.unwrap();
        }
}
