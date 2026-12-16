use cudarc::driver::sys::CUstream;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct StreamOwnerCuda {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: CUstream,
}
