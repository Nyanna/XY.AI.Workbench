use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::d::event::Event;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::plain_stream::PlainStream;
use crate::a::taken_via::TakenVia;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lane_with::lane_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::mem::drop;
use std::ops::Index;
use std::sync::atomic::Ordering;

#[test]
fn stream_without_notification_support_registers_nothing() {
    let (gc, count) = tracker();
    let (event, ctl) = Event::mock();
    drop(gc.submit(lane_with(PlainStream), event, 4));
    assert_eq!(count.load(Ordering::SeqCst), 0);
    ctl.complete();
    assert_eq!(gc.poll() [0].via, TakenVia::EventQuery);
}
