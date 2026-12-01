#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::marker::Copy;

impl DevBuf {
    pub(crate) fn fill<T: Copy>(&self, data: &[T]) {
            self.ctx.bind_to_thread().unwrap();
            unsafe { drv::memcpy_htod_sync(self.ptr, data) }.unwrap();
        }
}
