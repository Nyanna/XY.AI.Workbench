use crate::c::device_region::DeviceRegion;
use crate::b::device_state::DeviceState;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;
use cudarc::driver::result::free_sync;

impl Drop for DeviceRegion {
    fn drop(&mut self) {
        if self.len > 0 && self.state.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { free_sync(self.dev) };
        }
    }
}
