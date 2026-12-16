use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

/// The finished task's RAM output or failure.
pub(crate) fn task_output(task: &ResidentTaskHandle) -> Result<RamData, ResidentTaskError> {
    match task.result() {
        Some(Ok(StepOutput::Ram(data))) => Ok(data.clone()),
        Some(Err(TaskError::Failed(error))) => Err(error.clone()),
        other => panic!("unexpected task result: {other:?}"),
    }
}
