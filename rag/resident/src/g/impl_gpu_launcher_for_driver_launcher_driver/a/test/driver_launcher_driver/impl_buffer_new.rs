#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::clone::Clone;
use std::sync::Arc;

impl Buffer {
    pub(crate) fn new(ctx: &Arc<CudaContext>, words: usize) -> Buffer {
        ctx.bind_to_thread().unwrap();
        let bytes = words * 4;
        let ptr = unsafe { drv::malloc_sync(bytes) }.unwrap();
        unsafe { drv::memset_d8_sync(ptr, 0, bytes) }.unwrap();
        Buffer {
            ctx: Arc::clone(ctx),
            ptr,
        }
    }
}
