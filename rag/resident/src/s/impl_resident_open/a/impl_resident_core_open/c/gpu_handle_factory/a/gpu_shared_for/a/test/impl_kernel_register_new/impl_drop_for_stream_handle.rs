use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stream_handle::StreamHandle;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;
use cudarc::driver::result::stream::destroy;

impl Drop for StreamHandle {
    fn drop(&mut self) {
            if self.ctx.bind_to_thread().is_ok() {
                let _ = unsafe { destroy(self.raw) };
            }
        }
}
