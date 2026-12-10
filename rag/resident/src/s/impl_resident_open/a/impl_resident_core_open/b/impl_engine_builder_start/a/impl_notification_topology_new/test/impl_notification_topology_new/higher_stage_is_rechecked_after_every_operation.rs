#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_feed::ScriptedFeed;
use crate::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::entries_worker::entriesWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;
use std::option::Option::Some;
use std::time::Instant;
use std::vec::Vec;

#[test]
fn higher_stage_is_rechecked_after_every_operation() {
    let log = new_logWorker();
    let (g, _) = ScriptedFeed::boxed("g", &log, &[1, 1, 0]);
    let (c, _) = ScriptedFeed::boxed("c", &log, &[1]);
    let mut f = fixtureWorker(completion(), &log, vec![g], vec![c], 0);
    let mut stages = Vec::new();
    while let Some(s) = f.worker.run_once(Instant::now()) {
        stages.push(s);
    }
    assert_eq!(stages, vec![StageWorker::GpuFeed, StageWorker::GpuFeed, StageWorker::CpuFeed]);
    assert_eq!(
        entriesWorker(& f.log), vec!["feed:g", "feed:g", "feed:g", "feed:c", "feed:g",
                                     "feed:c", "expand"]
    );
}
