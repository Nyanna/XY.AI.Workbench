use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::c::mock_event_control::MockEventControl;
use std::thread::ThreadId;

pub(crate) enum Observation {
    GpuRun(u32, ThreadId, MockEventControl, CompletionCallback),
    CpuClaim(u32, ThreadId),
    CpuRun(u32, ThreadId),
    Write(u32, ThreadId),
}
