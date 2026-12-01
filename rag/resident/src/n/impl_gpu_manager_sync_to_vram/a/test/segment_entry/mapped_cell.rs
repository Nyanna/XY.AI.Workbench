use cudarc::driver::CudaContext;
use libc::c_void;
use std::sync::Arc;

pub(crate) struct MappedCell {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) host: *mut c_void,
        pub(crate) dev: u64,
    }
