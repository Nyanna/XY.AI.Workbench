use cudarc::driver::CudaContext;
use std::option::Option;
use std::ptr::NonNull;
use std::sync::Arc;

/// Pinned, zeroed host buffer.
pub(crate) struct PinnedBuffer {
    pub(crate) ptr: NonNull<u8>,
    pub(crate) len: usize,
    pub(crate) ctx: Option<Arc<CudaContext>>,
}
