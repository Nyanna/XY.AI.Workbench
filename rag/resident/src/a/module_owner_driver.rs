use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;
use cudarc::driver::sys::CUmodule;

pub(crate) struct ModuleOwnerDriver {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) raw: CUmodule,
}
