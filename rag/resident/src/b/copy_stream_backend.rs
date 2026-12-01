use crate::a::stream_owner_gpu::StreamOwnerGpu;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) struct CopyStreamBackend {
    pub(crate) owner: Arc<StreamOwnerGpu>,
}
