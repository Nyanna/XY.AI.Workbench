use cudarc::driver::CudaContext;
use cudarc::driver::sys;
use std::sync::Arc;
use cudarc::driver::sys::CUstream;

pub(crate) struct StreamHandle {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) raw: CUstream,
    }
