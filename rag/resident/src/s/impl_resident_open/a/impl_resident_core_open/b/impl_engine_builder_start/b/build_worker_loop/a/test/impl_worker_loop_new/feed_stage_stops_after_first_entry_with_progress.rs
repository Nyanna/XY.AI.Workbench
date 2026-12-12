#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::scripted_feed::ScriptedFeed;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::entries_worker::entriesWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::new_log_worker::new_logWorker;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn feed_stage_stops_after_first_entry_with_progress() {
    let log = new_logWorker();
    let (a, a_calls) = ScriptedFeed::boxed("a", &log, &[0]);
    let (b, b_calls) = ScriptedFeed::boxed("b", &log, &[2]);
    let (c, c_calls) = ScriptedFeed::boxed("c", &log, &[5]);
    let mut f = fixtureWorker(completion(), &log, vec![a, b, c], vec![], 0);
    assert_eq!(f.worker.run_once(Instant::now()), Some(StageWorker::GpuFeed));
    assert_eq!(a_calls.load(Ordering::SeqCst), 1);
    assert_eq!(b_calls.load(Ordering::SeqCst), 1);
    assert_eq!(c_calls.load(Ordering::SeqCst), 0);
    assert_eq!(entriesWorker(& f.log), vec!["feed:a", "feed:b"]);
}
