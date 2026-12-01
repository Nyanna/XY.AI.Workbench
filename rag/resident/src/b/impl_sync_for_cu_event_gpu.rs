use crate::a::cu_event_gpu::CuEventGpu;
use std::marker::Sync;

unsafe impl Sync for CuEventGpu {}
