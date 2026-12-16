use cudarc::driver::sys::CUmodule;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct ModuleOwnerDriver {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: CUmodule,
}
