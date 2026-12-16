use cudarc::driver::sys::CUevent;
use cudarc::driver::CudaContext;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) struct CuEventGpu {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: CUevent,
}
