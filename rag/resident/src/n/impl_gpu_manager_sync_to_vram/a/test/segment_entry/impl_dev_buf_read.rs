#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::default::Default;
use std::marker::Copy;
use std::vec::Vec;

impl DevBuf {
    pub(crate) fn read<T: Copy + Default>(&self, n: usize) -> Vec<T> {
            self.ctx.bind_to_thread().unwrap();
            let mut v = vec![T::default(); n];
            unsafe { drv::memcpy_dtoh_sync(&mut v, self.ptr) }.unwrap();
            v
        }
}
