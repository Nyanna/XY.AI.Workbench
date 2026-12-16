use cudarc::driver::CudaContext;
use cudarc::driver::sys::CUevent;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) struct CuEventGpu {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: CUevent,
}
