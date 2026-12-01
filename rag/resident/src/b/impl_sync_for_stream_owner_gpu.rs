use crate::a::stream_owner_gpu::StreamOwnerGpu;
use std::marker::Sync;

unsafe impl Sync for StreamOwnerGpu {}
