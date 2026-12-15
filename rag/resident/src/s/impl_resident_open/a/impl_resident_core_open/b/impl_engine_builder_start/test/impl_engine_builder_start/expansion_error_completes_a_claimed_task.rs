use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::entries_engine::entriesEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::foreign_spec::foreign_spec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::params_engine::paramsEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::start_with::start_with;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::trio_engine::trioEngine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::wait_until_engine::wait_untilEngine;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::a::task_error::TaskError::Failed;
use crate::a::task_state::TaskState::Completed;

#[test]
fn expansion_error_completes_a_claimed_task() {
    let log = new_logEngine();
    let engine = start_with(&trioEngine(&log));
    let task = engine.enqueue(foreign_spec(), paramsEngine(1)).unwrap();
    wait_untilEngine(|| task.state() == Completed);
    match task.result() {
        Some(Err(Failed(message))) => assert!(message.starts_with("plan:")),
        _ => panic!("expected a plan error"),
    }
    assert_eq!(entriesEngine(& log).iter().filter(|e | e.ends_with(":activate")).count(), 0);
}
