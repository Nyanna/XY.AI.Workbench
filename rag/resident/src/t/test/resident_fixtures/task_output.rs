use crate::a::task_error::TaskError;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_task_error::ResidentTaskError;

/// The finished task's RAM output or failure.
pub(crate) fn task_output(task: &ResidentTaskHandle) -> Result<RamData, ResidentTaskError> {
    match task.result() {
        Some(Ok(StepOutput::Ram(data))) => Ok(data.clone()),
        Some(Err(TaskError::Failed(error))) => Err(error.clone()),
        other => panic!("unexpected task result: {other:?}"),
    }
}
