use cudarc::driver::result::stream::destroy;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for StreamOwnerGpu {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { destroy(self.raw) };
        }
    }
}
