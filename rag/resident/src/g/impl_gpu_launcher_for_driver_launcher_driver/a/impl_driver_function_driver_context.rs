use crate::b::driver_function_driver::DriverFunctionDriver;
use crate::a::module_owner_driver::ModuleOwnerDriver;
use cudarc::driver::CudaContext;
use std::sync::Arc;

impl DriverFunctionDriver {
    pub(crate) fn context(&self) -> &Arc<CudaContext> {
        &self.module.ctx
    }
}
