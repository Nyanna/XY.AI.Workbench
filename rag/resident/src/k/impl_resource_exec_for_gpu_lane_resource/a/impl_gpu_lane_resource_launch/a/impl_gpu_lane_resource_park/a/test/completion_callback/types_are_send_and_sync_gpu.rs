use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
#[cfg(test)]
use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::tests::assert_send_gpu::assert_sendGpu;
#[cfg(test)]
use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::tests::assert_sync::assert_sync;

#[test]
fn types_are_send_and_syncGpu() {
    assert_sendGpu::<GpuCompletion>();
    assert_sync::<GpuCompletion>();
    assert_sendGpu::<CompletionCallback>();
    assert_sendGpu::<FinishedLane>();
}
