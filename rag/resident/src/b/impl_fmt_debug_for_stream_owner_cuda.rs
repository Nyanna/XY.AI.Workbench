use crate::a::stream_owner_cuda::StreamOwnerCuda;
use std::fmt;

impl fmt::Debug for StreamOwnerCuda {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StreamOwner").field("raw", &self.raw).finish()
    }
}
