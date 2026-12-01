use crate::a::stream_owner_gpu::StreamOwnerGpu;
use std::fmt;

impl fmt::Debug for StreamOwnerGpu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StreamOwner({:p})", self.raw)
    }
}
