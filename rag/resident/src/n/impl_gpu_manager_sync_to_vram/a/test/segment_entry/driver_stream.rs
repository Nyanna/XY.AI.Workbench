#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::stream_handle::StreamHandle;
use std::sync::Arc;

#[derive(Debug)]
    pub(crate) struct DriverStream {
        pub(crate) owner: Arc<StreamHandle>,
    }
