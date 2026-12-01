use crate::a::stream_owner_cuda::StreamOwnerCuda;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) struct CudaStream {
    pub(crate) owner: Arc<StreamOwnerCuda>,
}
