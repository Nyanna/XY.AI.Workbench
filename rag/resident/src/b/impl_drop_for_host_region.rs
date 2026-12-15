use crate::a::host_region::HostRegion;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use libc::c_void;
use std::ops::Drop;
use std::option::Option::Some;
use cudarc::driver::result::free_host;

impl Drop for HostRegion {
    fn drop(&mut self) {
        if let Some(ptr) = self.ptr {
            if self.ctx.bind_to_thread().is_ok() {
                let _ = unsafe { free_host(ptr.as_ptr().cast::<c_void>()) };
            }
        }
    }
}
