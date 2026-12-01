use crate::a::cu_event_gpu::CuEventGpu;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for CuEventGpu {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::event::destroy(self.raw) };
        }
    }
}
