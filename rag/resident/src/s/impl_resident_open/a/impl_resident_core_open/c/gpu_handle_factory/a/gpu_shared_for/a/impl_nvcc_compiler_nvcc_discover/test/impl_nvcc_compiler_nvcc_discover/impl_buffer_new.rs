use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::buffer::Buffer;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use std::clone::Clone;
use std::sync::Arc;
use cudarc::driver::result::malloc_sync;
use cudarc::driver::result::memset_d8_sync;

impl Buffer {
    pub(crate) fn new(ctx: &Arc<CudaContext>, words: usize) -> Buffer {
        ctx.bind_to_thread().unwrap();
        let bytes = words * 4;
        let ptr = unsafe { malloc_sync(bytes) }.unwrap();
        unsafe { memset_d8_sync(ptr, 0, bytes) }.unwrap();
        Buffer {
            ctx: Arc::clone(ctx),
            ptr,
        }
    }
}
