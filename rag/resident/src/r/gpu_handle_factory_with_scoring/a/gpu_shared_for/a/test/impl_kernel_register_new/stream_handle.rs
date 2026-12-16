use cudarc::driver::sys::CUstream;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct StreamHandle {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) raw: CUstream,
    }
