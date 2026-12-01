use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::test_engine::TestEngine;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn start_error(result: Result<TestEngine, EngineError>) -> EngineError {
    match result {
        Ok(_) => panic!("start unexpectedly succeeded"),
        Err(e) => e,
    }
}
