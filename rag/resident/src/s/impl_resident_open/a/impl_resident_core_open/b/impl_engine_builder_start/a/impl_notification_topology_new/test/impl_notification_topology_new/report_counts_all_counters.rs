#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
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
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_worker::submitWorker;

#[test]
fn report_counts_all_counters() {
    let log = new_logWorker();
    let gc = completion();
    submitWorker(&gc, 1).complete();
    submitWorker(&gc, 2).complete();
    let (g, _) = ScriptedFeed::boxed("g", &log, &[2, 0, 0]);
    let (c, _) = ScriptedFeed::boxed("c", &log, &[3]);
    let mut f = fixtureWorker(gc, &log, vec![g], vec![c], 2);
    let report = f.worker.run_until_idle();
    assert_eq!(
        report, WorkerReport { operations : 1 + 1 + 1 + 2, gpu_results : 2, claimed : 5,
        expanded : 2, }
    );
}
