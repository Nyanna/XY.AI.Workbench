use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::a::pool_config::PoolConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::test_task_engine::TestTaskEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::base_engine::baseEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::foreign_spec::foreign_spec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::thread;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn no_accepted_task_is_lost_during_shutdownNo() {
    let log = new_logEngine();
    let late = LateSink::new();
    let mut builder = baseEngine(&late)
        .workers(PoolConfig {
            min_workers: 2,
            max_workers: Some(2),
        });
    for probe in trioEngine(&log) {
        builder = builder.subengine(probe);
    }
    let engine = builder.start().unwrap();
    let tasks: Vec<TestTaskEngine> = thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let mut accepted = Vec::new();
                    loop {
                        match engine.enqueue(foreign_spec(), paramsEngine(1)) {
                            Ok(task) => accepted.push(task),
                            Err(EngineError::ShutDown) => break accepted,
                            Err(other) => panic!("unexpected error: {other}"),
                        }
                    }
                })
            })
            .collect();
        thread::sleep(Duration::from_millis(20));
        assert!(engine.shutdown().is_ok());
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(! tasks.is_empty());
    assert!(tasks.iter().all(| t | t.state() != TaskState::Enqueued));
}
