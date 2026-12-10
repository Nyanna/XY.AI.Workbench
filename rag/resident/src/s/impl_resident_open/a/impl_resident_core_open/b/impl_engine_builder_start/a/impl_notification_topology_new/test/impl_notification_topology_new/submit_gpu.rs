use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::d::event::Event;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lane_gpu_completion::laneGpuCompletion;

pub(crate) fn submitGpu(gc: &GpuCompletion, tag: u64) -> (CompletionCallback, MockEventControl) {
    let (event, ctl) = Event::mock();
    (gc.submit(laneGpuCompletion(), event, tag), ctl)
}
