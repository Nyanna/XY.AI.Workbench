use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct DriverQueryGpu {
    pub(crate) ctx: Arc<CudaContext>,
}
