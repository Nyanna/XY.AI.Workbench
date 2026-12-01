#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for Buffer {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::free_sync(self.ptr) };
        }
    }
}
