#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;
use std::sync::atomic::Ordering;

#[test]
fn failed_expansion_counts_as_consumed_and_loop_terminates() {
    let log = new_logWorker();
    let mut f = fixtureWorker(completion(), &log, vec![], vec![], 5);
    let report = f.worker.run_until_idle();
    assert_eq!(
        report, WorkerReport { operations : 5, gpu_results : 0, claimed : 0, expanded :
        5, }
    );
    assert!(report.progress());
    assert_eq!(f.expand_calls.load(Ordering::SeqCst), 6);
}
