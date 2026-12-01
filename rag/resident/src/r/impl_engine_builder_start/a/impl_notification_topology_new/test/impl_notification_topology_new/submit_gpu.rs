use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_launch::a::impl_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::d::event::Event;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lane_gpu_completion::laneGpuCompletion;

pub(crate) fn submitGpu(gc: &GpuCompletion, tag: u64) -> (CompletionCallback, MockEventControl) {
    let (event, ctl) = Event::mock();
    (gc.submit(laneGpuCompletion(), event, tag), ctl)
}
