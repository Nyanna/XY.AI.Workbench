use crate::a::stream_owner_cuda::StreamOwnerCuda;
use std::marker::Send;

unsafe impl Send for StreamOwnerCuda {}
