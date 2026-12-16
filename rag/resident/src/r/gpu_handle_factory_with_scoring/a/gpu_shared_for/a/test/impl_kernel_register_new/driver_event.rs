use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;

pub(crate) struct DriverEvent {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) raw: sys::CUevent,
    }
