use crate::a::cu_event_gpu::CuEventGpu;
use std::marker::Send;

unsafe impl Send for CuEventGpu {}
