use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::buffer::Buffer;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::vec::Vec;
use cudarc::driver::result::memcpy_dtoh_sync;

impl Buffer {
    pub(crate) fn read(&self, words: usize) -> Vec<u32> {
        self.ctx.bind_to_thread().unwrap();
        let mut out = vec![0u32; words];
        unsafe { memcpy_dtoh_sync(&mut out, self.ptr) }.unwrap();
        out
    }
}
