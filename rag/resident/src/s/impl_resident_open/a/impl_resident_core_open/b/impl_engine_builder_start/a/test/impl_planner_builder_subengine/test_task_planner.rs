use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::g::task_spec::TaskSpec;
use std::string::String;

pub(crate) type TestTaskPlanner = Task<TaskSpec, StepOutput, String>;
