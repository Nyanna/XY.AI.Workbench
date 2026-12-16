use cudarc::driver::result::malloc_sync;
use cudarc::driver::result::memcpy_htod_sync;
use cudarc::driver::result::memset_d8_sync;
use std::mem::size_of_val;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::dev_buf::DevBuf;
use cudarc::driver::CudaContext;
use cudarc::driver::result;
use std::clone::Clone;
use std::cmp::Ord;
use std::marker::Copy;
use std::sync::Arc;

impl DevBuf {
    pub(crate) fn from_slice<T: Copy>(ctx: &Arc<CudaContext>, data: &[T]) -> DevBuf {
            ctx.bind_to_thread().unwrap();
            let bytes = size_of_val(data).max(8);
            let ptr = unsafe { malloc_sync(bytes) }.unwrap();
            unsafe { memset_d8_sync(ptr, 0, bytes) }.unwrap();
            if !data.is_empty() {
                unsafe { memcpy_htod_sync(ptr, data) }.unwrap();
            }
            DevBuf {
                ctx: Arc::clone(ctx),
                ptr,
            }
        }
}
