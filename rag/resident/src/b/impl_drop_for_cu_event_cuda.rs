use cudarc::driver::result::event::destroy;
use crate::a::cu_event_cuda::CuEventCuda;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for CuEventCuda {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { destroy(self.raw) };
        }
    }
}
