use crate::e::lane::Lane;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) struct CopyStream {
    pub(crate) owner: Arc<StreamOwnerGpu>,
    pub(crate) lane: Lane,
    pub(crate) gate: Mutex<()>,
}
