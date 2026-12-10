use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use std::default::Default;

pub(crate) fn task_handle(data: ResidentTask) -> ResidentTaskHandle {
    Task::new(data, TaskParams::default())
}
