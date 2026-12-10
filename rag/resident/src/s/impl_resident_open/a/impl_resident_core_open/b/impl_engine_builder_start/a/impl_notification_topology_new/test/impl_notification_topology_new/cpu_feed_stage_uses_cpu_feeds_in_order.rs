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
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn cpu_feed_stage_uses_cpu_feeds_in_order() {
    let log = new_logWorker();
    let (a, _) = ScriptedFeed::boxed("a", &log, &[0]);
    let (b, b_calls) = ScriptedFeed::boxed("b", &log, &[1]);
    let (c, c_calls) = ScriptedFeed::boxed("c", &log, &[1]);
    let mut f = fixtureWorker(completion(), &log, vec![], vec![a, b, c], 0);
    assert_eq!(f.worker.run_once(Instant::now()), Some(StageWorker::CpuFeed));
    assert_eq!(b_calls.load(Ordering::SeqCst), 1);
    assert_eq!(c_calls.load(Ordering::SeqCst), 0);
}
