use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_gpu::submitGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::sync::atomic::Ordering;

#[test]
fn late_callback_after_take_is_harmless_but_notifies() {
    let (gc, count) = tracker();
    let (cb, ctl) = submitGpu(&gc, 6);
    ctl.complete();
    assert_eq!(gc.poll().len(), 1);
    cb.fire();
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert!(gc.poll().is_empty());
    assert_eq!(gc.in_flight(), 0);
}
