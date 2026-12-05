use crate::a::launch::Launch;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::e::resource_exec::ResourceExec;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::build_cpu::build_cpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn cpu_run_panic_abandons_claims_and_returns_the_lane() {
    let mut runner = TestRunner::new(Launch::Finished);
    runner.panic_run = true;
    let fx = build_cpu(Arc::new(runner), Arc::new(AtomicUsize::new(0)));
    let ticket = entryLane(&fx.own, 1, None, &[]);
    let claim = fx.own.take().unwrap();
    fx.res.execute(claim, fx.lease());
    assert_eq!(ticket.state(), StateQueue::Abandoned);
    assert_eq!(fx.active.load(Ordering::SeqCst), 0);
    assert_eq!(fx.res.lanes.idle_lanes(), 1);
}
