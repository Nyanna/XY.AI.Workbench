use crate::o::engine::Engine;
#[cfg(test)]
use crate::r::impl_engine_builder_workers::tests::step_engine::StepEngine;
use crate::f::step_output::StepOutput;
use crate::g::task_spec::TaskSpec;
use std::string::String;

pub(crate) type TestEngine = Engine<TaskSpec, StepOutput, String, StepEngine, (), ()>;
