use crate::c::device_region::DeviceRegion;
use crate::b::device_state::DeviceState;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::ops::Drop;

impl Drop for DeviceRegion {
    fn drop(&mut self) {
        if self.len > 0 && self.state.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::free_sync(self.dev) };
        }
    }
}
