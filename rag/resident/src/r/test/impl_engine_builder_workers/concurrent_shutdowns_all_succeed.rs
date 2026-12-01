use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::probe::Probe;
use crate::p::impl_drop_for_engine::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::start_with::start_with;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::trio_engine::trioEngine;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::thread;
use std::vec::Vec;

#[test]
fn concurrent_shutdowns_all_succeed() {
    let log = new_logEngine();
    let engine = start_with(&trioEngine(&log));
    let reports: Vec<_> = thread::scope(|s| {
        let handles: Vec<_> = (0..4).map(|_| s.spawn(|| engine.shutdown())).collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert!(reports.iter().all(| r | r.is_ok()));
    assert!(! engine.is_running());
}
