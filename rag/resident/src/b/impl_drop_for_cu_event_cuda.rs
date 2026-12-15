use crate::a::cu_event_cuda::CuEventCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;
use cudarc::driver::result::event::destroy;

impl Drop for CuEventCuda {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { destroy(self.raw) };
        }
    }
}
