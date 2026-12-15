use crate::a::stream_owner_cuda::StreamOwnerCuda;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for StreamOwnerCuda {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("StreamOwner").field("raw", &self.raw).finish()
    }
}
