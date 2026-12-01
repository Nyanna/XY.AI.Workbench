use crate::a::batch_limit::BatchLimit;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_lane::FxLane;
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
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::cpu_fx::cpu_fx;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::entry_lane::entryLane;
use std::option::Option::Some;

#[test]
fn single_task_limit_runs_alone() {
    let fx = cpu_fx(BatchLimit::Tasks(1));
    entryLane(&fx.own, 1, Some("a"), &[]);
    let t2 = entryLane(&fx.own, 2, Some("a"), &[]);
    fx.exec_own();
    assert_eq!(fx.runner.run_ids(), vec![vec![1]]);
    assert_eq!(t2.state(), StateQueue::Pending);
}
