use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::resident_error::ResidentError::Task as ResidentErrorTask;
use crate::a::task_error::TaskError::Cancelled;
use crate::a::task_error::TaskError::Failed;
use futures::executor::block_on;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

/// Blocks until `task` finishes and returns its final step output.
pub(crate) fn wait_task(task: &ResidentTaskHandle) -> Result<StepOutput, ResidentError> {
    match block_on(task.wait()) {
        Ok(output) => Ok(output.clone()),
        Err(Cancelled) => Err(ResidentErrorTask("cancelled".to_string())),
        Err(Failed(error)) => Err(ResidentErrorTask(error.to_string())),
    }
}
