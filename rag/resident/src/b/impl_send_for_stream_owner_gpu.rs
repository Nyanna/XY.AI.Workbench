use crate::a::stream_owner_gpu::StreamOwnerGpu;
use std::marker::Send;

unsafe impl Send for StreamOwnerGpu {}
