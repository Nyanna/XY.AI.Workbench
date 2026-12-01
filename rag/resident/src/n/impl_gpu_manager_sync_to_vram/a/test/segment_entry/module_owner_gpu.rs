use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;

pub(crate) struct ModuleOwnerGpu {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) raw: sys::CUmodule,
    }
