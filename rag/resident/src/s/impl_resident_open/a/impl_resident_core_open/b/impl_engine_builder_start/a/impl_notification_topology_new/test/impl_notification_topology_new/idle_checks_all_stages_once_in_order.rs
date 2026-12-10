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
use std::option::Option::None;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn idle_checks_all_stages_once_in_order() {
    let log = new_logWorker();
    let (g, gc_calls) = ScriptedFeed::boxed("g", &log, &[]);
    let (c, cc_calls) = ScriptedFeed::boxed("c", &log, &[]);
    let mut f = fixtureWorker(completion(), &log, vec![g], vec![c], 0);
    assert_eq!(f.worker.run_once(Instant::now()), None);
    assert_eq!(entriesWorker(& f.log), vec!["feed:g", "feed:c", "expand"]);
    assert_eq!(gc_calls.load(Ordering::SeqCst), 1);
    assert_eq!(cc_calls.load(Ordering::SeqCst), 1);
    assert_eq!(f.expand_calls.load(Ordering::SeqCst), 1);
}
