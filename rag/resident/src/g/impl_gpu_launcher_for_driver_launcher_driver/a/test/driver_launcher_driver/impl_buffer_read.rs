#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::vec::Vec;

impl Buffer {
    pub(crate) fn read(&self, words: usize) -> Vec<u32> {
        self.ctx.bind_to_thread().unwrap();
        let mut out = vec![0u32; words];
        unsafe { drv::memcpy_dtoh_sync(&mut out, self.ptr) }.unwrap();
        out
    }
}
