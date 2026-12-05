use crate::a::batch_limit::BatchLimit;
use crate::b::event_error::EventError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_lane::FxLane;
use crate::e::lane::Lane;
use crate::h::lane_resource::GpuLaneResource;
use crate::a::launch::Launch;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::build_lane::buildLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::gpu_lane::gpu_lane;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[test]
fn pending_without_tracker_is_finished_inline() {
    let done = Arc::new(AtomicBool::new(true));
    let fail = Arc::new(AtomicBool::new(false));
    let fx = buildLane(
        BatchLimit::Tasks(1),
        vec![gpu_lane(& done, & fail)],
        TestRunner::new(Launch::Pending),
        false,
    );
    let t = entryLane(&fx.own, 1, Some("a"), &[]);
    fx.exec_own();
    assert_eq!(fx.runner.collects.lock().unwrap().len(), 1);
    assert!(fx.runner.collects.lock().unwrap() [0].1.is_ok());
    assert_eq!(t.state(), StateQueue::Succeeded);
    assert_eq!(fx.res.idle_lanes(), 1);
}
