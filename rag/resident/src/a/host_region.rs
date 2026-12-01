use cudarc::driver::CudaContext;
use std::option::Option;
use std::ptr::NonNull;
use std::sync::Arc;
use std::sync::Mutex;

/// A pinned host arena. Dropping it frees the memory.
pub(crate) struct HostRegion {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) ptr: Option<NonNull<u8>>,
    pub(crate) len: usize,
    pub(crate) access: Mutex<()>,
}
