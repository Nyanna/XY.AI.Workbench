use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;
use cudarc::driver::sys::CUmodule;

pub(crate) struct ModuleOwnerGpu {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) raw: CUmodule,
    }
