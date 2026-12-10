#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mapped_cell::MappedCell;
use cudarc::driver::CudaContext;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys;
use std::clone::Clone;
use std::sync::Arc;

impl MappedCell {
    pub(crate) fn new(ctx: &Arc<CudaContext>) -> MappedCell {
            ctx.bind_to_thread().unwrap();
            let host = unsafe { drv::malloc_host(8, sys::CU_MEMHOSTALLOC_DEVICEMAP) }
                .unwrap();
            let mut dev: sys::CUdeviceptr = 0;
            unsafe { sys::cuMemHostGetDevicePointer_v2(&mut dev, host, 0) }
                .result()
                .unwrap();
            unsafe { std::ptr::write_bytes(host.cast::<u8>(), 0, 8) };
            MappedCell {
                ctx: Arc::clone(ctx),
                host,
                dev: dev as u64,
            }
        }
}
