use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_mode::NotifyMode;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_stream::NotifyStream;
use crate::a::taken_via::TakenVia;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::lane_with::lane_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::notify_stream_fn::notify_stream;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::mem::drop;
use std::ops::Index;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn stream_notification_wakes_and_hands_over_lane() {
    let (gc, count) = tracker();
    let (stream, stored) = notify_stream(NotifyMode::Store);
    let (event, _ctl) = Event::mock();
    drop(gc.submit(lane_with(stream), event, 1));
    assert!(stored.lock().unwrap().is_some());
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert!(gc.poll().is_empty());
    let notify = stored.lock().unwrap().take().unwrap();
    thread::spawn(notify).join().unwrap();
    assert_eq!(count.load(Ordering::SeqCst), 1);
    let done = gc.poll();
    assert_eq!(done.len(), 1);
    assert_eq!(done[0].via, TakenVia::Callback);
    assert!(done[0].result.is_ok());
}
