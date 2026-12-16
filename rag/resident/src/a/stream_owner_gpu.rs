use cudarc::driver::CudaContext;
use cudarc::driver::sys::CUstream;
use std::sync::Arc;

pub(crate) struct StreamOwnerGpu {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: CUstream,
}
