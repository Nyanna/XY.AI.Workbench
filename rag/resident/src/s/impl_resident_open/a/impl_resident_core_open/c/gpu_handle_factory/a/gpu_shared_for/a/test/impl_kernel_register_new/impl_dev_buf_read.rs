use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::default::Default;
use std::marker::Copy;
use std::vec::Vec;
use cudarc::driver::result::memcpy_dtoh_sync;

impl DevBuf {
    pub(crate) fn read<T: Copy + Default>(&self, n: usize) -> Vec<T> {
            self.ctx.bind_to_thread().unwrap();
            let mut v = vec![T::default(); n];
            unsafe { memcpy_dtoh_sync(&mut v, self.ptr) }.unwrap();
            v
        }
}
