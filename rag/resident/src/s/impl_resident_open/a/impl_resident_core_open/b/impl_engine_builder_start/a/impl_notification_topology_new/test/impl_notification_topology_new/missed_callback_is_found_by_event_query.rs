use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
use crate::a::taken_via::TakenVia;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_gpu::submitGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::ops::Index;
use std::sync::atomic::Ordering;

#[test]
fn missed_callback_is_found_by_event_query() {
    let (gc, count) = tracker();
    let (_cb, ctl) = submitGpu(&gc, 3);
    ctl.complete();
    let done = gc.poll();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].via, TakenVia::EventQuery);
    assert!(done[0].result.is_ok());
    assert_eq!(count.load(Ordering::SeqCst), 0);
}
