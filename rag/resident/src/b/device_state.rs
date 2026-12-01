use crate::a::mapped_root::MappedRoot;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use cudarc::driver::CudaContext;
use std::sync::Arc;
use std::sync::Mutex;

/// Everything the backend keeps per retained device.
pub(crate) struct DeviceState {
    pub(crate) ctx: Arc<CudaContext>,
    pub(crate) copy: Arc<StreamOwnerCuda>,
    pub(crate) gate: Mutex<()>,
    pub(crate) root: Arc<MappedRoot>,
    pub(crate) next_table: Mutex<usize>,
}
