use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use std::string::String;

pub(crate) type TestTaskChain = Task<String, StepOutput, String>;
