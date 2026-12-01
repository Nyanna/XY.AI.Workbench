use crate::q::engine_builder::EngineBuilder;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::step_engine::StepEngine;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
use std::string::String;

pub(crate) type TestBuilderEngine = EngineBuilder<TaskSpec, StepOutput, String, StepEngine, (), ()>;
