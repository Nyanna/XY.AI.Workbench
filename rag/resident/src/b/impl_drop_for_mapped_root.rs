use crate::a::mapped_root::MappedRoot;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use libc::c_void;
use std::ops::Drop;

impl Drop for MappedRoot {
    fn drop(&mut self) {
        if self.ctx.bind_to_thread().is_ok() {
            let _ = unsafe { drv::free_host(self.host.as_ptr().cast::<c_void>()) };
        }
    }
}
