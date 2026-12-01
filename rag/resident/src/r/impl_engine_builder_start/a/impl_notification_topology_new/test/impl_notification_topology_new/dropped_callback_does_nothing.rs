use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_launch::a::impl_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_gpu::submitGpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::mem::drop;
use std::sync::atomic::Ordering;

#[test]
fn dropped_callback_does_nothing() {
    let (gc, count) = tracker();
    let (cb, _ctl) = submitGpu(&gc, 8);
    drop(cb);
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert!(gc.poll().is_empty());
    assert_eq!(gc.in_flight(), 1);
}
