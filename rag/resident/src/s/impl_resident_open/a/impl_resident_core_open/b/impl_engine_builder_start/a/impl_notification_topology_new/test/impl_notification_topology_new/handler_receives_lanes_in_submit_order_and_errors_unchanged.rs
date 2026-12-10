#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_worker::submitWorker;
use std::ops::Deref;

#[test]
fn handler_receives_lanes_in_submit_order_and_errors_unchanged() {
    let log = new_logWorker();
    let gc = completion();
    let c0 = submitWorker(&gc, 10);
    let c1 = submitWorker(&gc, 11);
    let c2 = submitWorker(&gc, 12);
    c2.complete();
    c1.fail("bad");
    c0.complete();
    let mut f = fixtureWorker(gc, &log, vec![], vec![], 0);
    let report = f.worker.run_until_idle();
    assert_eq!(report.gpu_results, 3);
    assert_eq!(report.operations, 1);
    assert_eq!(* f.handled.lock().unwrap(), vec![(10, true), (11, false), (12, true)]);
}
