use cudarc::driver::CudaContext;
use std::ptr::NonNull;
use std::sync::Arc;

/// Eight bytes of device-mapped pinned host memory that the device reads with acquire.
pub(crate) struct MappedRoot {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) host: NonNull<u8>,
    pub(crate) dev: u64,
}
