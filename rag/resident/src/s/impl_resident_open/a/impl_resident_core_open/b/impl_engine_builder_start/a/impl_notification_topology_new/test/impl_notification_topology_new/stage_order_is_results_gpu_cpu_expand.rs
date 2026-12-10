#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_feed::ScriptedFeed;
use crate::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_worker::submitWorker;
use std::option::Option::Some;
use std::time::Instant;
use std::vec::Vec;

#[test]
fn stage_order_is_results_gpu_cpu_expand() {
    let log = new_logWorker();
    let gc = completion();
    submitWorker(&gc, 7).complete();
    let (g, _) = ScriptedFeed::boxed("g", &log, &[1]);
    let (c, _) = ScriptedFeed::boxed("c", &log, &[2]);
    let mut f = fixtureWorker(gc, &log, vec![g], vec![c], 1);
    let mut stages = Vec::new();
    while let Some(s) = f.worker.run_once(Instant::now()) {
        stages.push(s);
    }
    assert_eq!(
        stages, vec![StageWorker::GpuResults, StageWorker::GpuFeed, StageWorker::CpuFeed, StageWorker::Expand]
    );
}
