use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::marker::Copy;
use cudarc::driver::result::memcpy_htod_sync;

impl DevBuf {
    pub(crate) fn fill<T: Copy>(&self, data: &[T]) {
            self.ctx.bind_to_thread().unwrap();
            unsafe { memcpy_htod_sync(self.ptr, data) }.unwrap();
        }
}
