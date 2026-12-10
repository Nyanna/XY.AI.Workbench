#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_feed::ScriptedFeed;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;

#[test]
fn claimed_includes_calls_without_progress_and_with_progress() {
    let log = new_logWorker();
    let (a, _) = ScriptedFeed::boxed("a", &log, &[0, 0]);
    let (b, _) = ScriptedFeed::boxed("b", &log, &[4, 0]);
    let mut f = fixtureWorker(completion(), &log, vec![a, b], vec![], 0);
    let report = f.worker.run_until_idle();
    assert_eq!(report.claimed, 4);
    assert_eq!(report.operations, 1);
}
