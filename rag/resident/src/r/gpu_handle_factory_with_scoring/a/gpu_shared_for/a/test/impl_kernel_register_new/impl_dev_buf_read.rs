use cudarc::driver::result::memcpy_dtoh_sync;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use cudarc::driver::result;
use std::default::Default;
use std::marker::Copy;
use std::vec::Vec;

impl DevBuf {
    pub(crate) fn read<T: Copy + Default>(&self, n: usize) -> Vec<T> {
            self.ctx.bind_to_thread().unwrap();
            let mut v = vec![T::default(); n];
            unsafe { memcpy_dtoh_sync(&mut v, self.ptr) }.unwrap();
            v
        }
}
