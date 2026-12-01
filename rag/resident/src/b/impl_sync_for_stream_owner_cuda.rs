use crate::a::stream_owner_cuda::StreamOwnerCuda;
use std::marker::Sync;

unsafe impl Sync for StreamOwnerCuda {}
