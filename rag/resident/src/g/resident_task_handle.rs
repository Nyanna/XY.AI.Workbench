use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;

pub(crate) type ResidentTaskHandle = Task<ResidentTask, StepOutput, ResidentTaskError>;
