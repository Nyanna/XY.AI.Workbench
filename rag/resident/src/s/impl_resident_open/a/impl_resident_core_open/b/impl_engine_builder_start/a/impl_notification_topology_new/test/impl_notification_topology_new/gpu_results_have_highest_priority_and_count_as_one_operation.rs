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
use std::clone::Clone;
use std::ops::Deref;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn gpu_results_have_highest_priority_and_count_as_one_operation() {
    let log = new_logWorker();
    let gc = completion();
    let a = submitWorker(&gc, 1);
    let b = submitWorker(&gc, 2);
    a.complete();
    b.fail("boom");
    let (g, g_calls) = ScriptedFeed::boxed("g", &log, &[3]);
    let mut f = fixtureWorker(Arc::clone(&gc), &log, vec![g], vec![], 1);
    assert_eq!(f.worker.run_once(Instant::now()), Some(StageWorker::GpuResults));
    assert_eq!(g_calls.load(Ordering::SeqCst), 0);
    assert_eq!(f.expand_calls.load(Ordering::SeqCst), 0);
    assert_eq!(* f.handled.lock().unwrap(), vec![(1, true), (2, false)]);
    assert_eq!(gc.in_flight(), 0);
}
