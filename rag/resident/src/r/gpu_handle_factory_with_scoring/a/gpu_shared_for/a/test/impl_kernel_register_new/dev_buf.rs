use cudarc::driver::CudaContext;
use cudarc::driver::sys::CUdeviceptr;
use std::sync::Arc;

pub(crate) struct DevBuf {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) ptr: CUdeviceptr,
    }
