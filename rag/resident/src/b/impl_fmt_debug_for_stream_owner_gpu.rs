use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use std::fmt;

impl Debug for StreamOwnerGpu {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "StreamOwner({:p})", self.raw)
    }
}
