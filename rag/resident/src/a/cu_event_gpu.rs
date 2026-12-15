use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;
use cudarc::driver::sys::CUevent;

#[derive(Debug)]
pub(crate) struct CuEventGpu {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: CUevent,
}
