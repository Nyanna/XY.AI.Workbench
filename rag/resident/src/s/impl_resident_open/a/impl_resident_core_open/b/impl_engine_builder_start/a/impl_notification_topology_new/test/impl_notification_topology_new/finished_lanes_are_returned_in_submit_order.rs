use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_gpu::submitGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn finished_lanes_are_returned_in_submit_order() {
    let (gc, _) = tracker();
    let (cb0, _c0) = submitGpu(&gc, 0);
    let (_cb1, c1) = submitGpu(&gc, 1);
    let (_cb2, _c2) = submitGpu(&gc, 2);
    let (cb3, _c3) = submitGpu(&gc, 3);
    cb3.fire();
    c1.complete();
    cb0.fire();
    let tags: Vec<u64> = gc.poll().iter().map(|f| f.tag).collect();
    assert_eq!(tags, vec![0, 1, 3]);
    assert_eq!(gc.in_flight(), 1);
}
