use cudarc::driver::sys::CUdeviceptr;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct DevBuf {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) ptr: CUdeviceptr,
    }
