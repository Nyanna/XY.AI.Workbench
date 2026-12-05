use crate::a::launch::Launch;
use crate::a::lock::lock;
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
use std::clone::Clone;
#[test]
fn cpu_pending_launch_is_collected_with_an_error() {
    let runner = Arc::new(TestRunner::new(Launch::Pending));
    let fx = build_cpu(runner.clone(), Arc::new(AtomicUsize::new(0)));
    entryLane(&fx.own, 1, None, &[]);
    let claim = fx.own.take().unwrap();
    fx.res.execute(claim, fx.lease());
    let collects = lock(&runner.collects);
    assert_eq!(collects.len(), 1);
    assert_eq!(collects[0].0, vec![1]);
    assert!(collects[0].1.is_err());
    assert_eq!(fx.active.load(Ordering::SeqCst), 0);
    assert_eq!(fx.res.lanes.idle_lanes(), 1);
}
