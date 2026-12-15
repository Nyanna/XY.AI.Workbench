use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;
use cudarc::driver::sys::CUevent;

pub(crate) struct DriverEvent {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) raw: CUevent,
    }
