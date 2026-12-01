use crate::a::cu_event_cuda::CuEventCuda;
use std::marker::Send;

unsafe impl Send for CuEventCuda {}
