use crate::l::engine_step::EngineStep;
use crate::g::task_spec::TaskSpec;
use std::string::String;

pub(crate) type StepEngine = EngineStep<TaskSpec, String>;
