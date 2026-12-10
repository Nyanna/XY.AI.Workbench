use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;

#[test]
fn empty_poll_returns_nothing() {
    let (gc, _) = tracker();
    assert!(gc.poll().is_empty());
    assert_eq!(gc.in_flight(), 0);
}
