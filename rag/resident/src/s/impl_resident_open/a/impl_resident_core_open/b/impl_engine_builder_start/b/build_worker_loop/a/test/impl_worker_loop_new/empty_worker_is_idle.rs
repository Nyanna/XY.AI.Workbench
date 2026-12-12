#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::new_log_worker::new_logWorker;
use std::default::Default;
use std::option::Option::None;
use std::time::Instant;

#[test]
fn empty_worker_is_idle() {
    let log = new_logWorker();
    let mut f = fixtureWorker(completion(), &log, vec![], vec![], 0);
    assert_eq!(f.worker.run_once(Instant::now()), None);
    assert_eq!(f.worker.run_until_idle(), WorkerReport::default());
    assert!(! WorkerReport::default().progress());
}
