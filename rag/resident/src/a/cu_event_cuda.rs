use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) struct CuEventCuda {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: sys::CUevent,
}
