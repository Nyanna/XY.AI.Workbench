use crate::a::pinned_buffer::PinnedBuffer;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use libc::c_void;
use std::ops::Drop;
use std::option::Option::Some;

impl Drop for PinnedBuffer {
    fn drop(&mut self) {
        if self.len == 0 {
            return;
        }
        if let Some(ctx) = &self.ctx {
            if ctx.bind_to_thread().is_ok() {
                let _ = unsafe { drv::free_host(self.ptr.as_ptr().cast::<c_void>()) };
            }
        }
    }
}
