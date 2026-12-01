use crate::a::stream_owner_cuda::StreamOwnerCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for StreamOwnerCuda {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::stream::destroy(self.raw) };
        }
    }
}
