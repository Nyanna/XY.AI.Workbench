use crate::b::driver_loader_driver::DriverLoaderDriver;
use cudarc::driver::CudaContext;
use std::sync::Arc;

impl DriverLoaderDriver {
    pub(crate) fn context(&self) -> &Arc<CudaContext> {
        &self.ctx
    }
}
