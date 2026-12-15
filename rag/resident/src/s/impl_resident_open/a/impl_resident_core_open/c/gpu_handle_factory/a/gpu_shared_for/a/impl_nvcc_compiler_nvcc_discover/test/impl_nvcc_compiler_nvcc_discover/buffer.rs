use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;
use cudarc::driver::sys::CUdeviceptr;

pub(crate) struct Buffer {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) ptr: CUdeviceptr,
}
