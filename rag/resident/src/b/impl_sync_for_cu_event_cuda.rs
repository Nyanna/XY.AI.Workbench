use crate::a::cu_event_cuda::CuEventCuda;
use std::marker::Sync;

unsafe impl Sync for CuEventCuda {}
