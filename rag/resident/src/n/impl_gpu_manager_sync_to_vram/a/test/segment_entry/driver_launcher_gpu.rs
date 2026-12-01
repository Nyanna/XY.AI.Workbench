#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::stream_handle::StreamHandle;
use cudarc::driver::CudaContext;
use std::sync::Arc;

pub(crate) struct DriverLauncherGpu {
        pub(crate) ctx: Arc<CudaContext>,
        pub(crate) owner: Arc<StreamHandle>,
    }
