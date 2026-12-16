use cudarc::driver::result::stream::destroy;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for StreamOwnerCuda {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { destroy(self.raw) };
        }
    }
}
