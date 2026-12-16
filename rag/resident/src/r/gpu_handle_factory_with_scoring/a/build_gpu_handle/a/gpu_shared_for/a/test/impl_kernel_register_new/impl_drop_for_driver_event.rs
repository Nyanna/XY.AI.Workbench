use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::driver_event::DriverEvent;
use cudarc::driver::result::event::destroy;
use std::ops::Drop;

impl Drop for DriverEvent {
    fn drop(&mut self) {
            if self.ctx.bind_to_thread().is_ok() {
                let _ = unsafe { destroy(self.raw) };
            }
        }
}
