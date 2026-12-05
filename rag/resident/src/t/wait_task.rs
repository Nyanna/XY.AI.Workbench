use crate::a::task_error::TaskError;
use crate::f::step_output::StepOutput;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_error::ResidentError;
use std::clone::Clone;
use std::result::Result;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

/// Blocks until `task` finishes and returns its final step output.
pub(crate) fn wait_task(task: &ResidentTaskHandle) -> Result<StepOutput, ResidentError> {
    match futures::executor::block_on(task.wait()) {
        Ok(output) => Ok(output.clone()),
        Err(TaskError::Cancelled) => Err(ResidentError::Task("cancelled".to_string())),
        Err(TaskError::Failed(error)) => Err(ResidentError::Task(error.to_string())),
    }
}
