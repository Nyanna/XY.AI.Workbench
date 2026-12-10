use crate::q::engine_builder::EngineBuilder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::step_engine::StepEngine;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
use std::string::String;

pub(crate) type TestBuilderEngine = EngineBuilder<TaskSpec, StepOutput, String, StepEngine, (), ()>;
