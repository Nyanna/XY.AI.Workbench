use crate::a::stream_owner_gpu::StreamOwnerGpu;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for StreamOwnerGpu {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::stream::destroy(self.raw) };
        }
    }
}
