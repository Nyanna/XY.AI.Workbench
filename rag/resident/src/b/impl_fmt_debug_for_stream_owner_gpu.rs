use crate::a::stream_owner_gpu::StreamOwnerGpu;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for StreamOwnerGpu {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "StreamOwner({:p})", self.raw)
    }
}
