use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::d::event::Event;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::c::mock_event_control::MockEventControl;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_stream::NotifyStream;
use crate::a::taken_via::TakenVia;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lane_with::lane_with;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_stream_fn::notify_stream;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::mem::drop;
use std::ops::Index;
use std::sync::atomic::Ordering;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode::Fail;

#[test]
fn failed_stream_registration_keeps_event_query_path() {
    let (gc, count) = tracker();
    let (stream, _) = notify_stream(Fail);
    let (event, ctl) = Event::mock();
    drop(gc.submit(lane_with(stream), event, 3));
    assert_eq!(gc.in_flight(), 1);
    ctl.complete();
    let done = gc.poll();
    assert_eq!(done[0].via, TakenVia::EventQuery);
    assert_eq!(count.load(Ordering::SeqCst), 0);
}
