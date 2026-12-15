use cudarc::driver::CudaContext;
use cudarc::driver::sys::CUevent;
use std::sync::Arc;

pub(crate) struct DriverEvent {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) raw: CUevent,
    }
