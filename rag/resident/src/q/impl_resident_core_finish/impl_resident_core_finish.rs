use crate::a::resident_error::ResidentError::Task as ResidentErrorTask;
use crate::a::task_error::TaskError::Cancelled;
use crate::a::task_error::TaskError::Failed;
use futures::executor::block_on;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::c::task_result::TaskResult;
use crate::a::task_result_kind::TaskResultKind;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::q::impl_resident_core_finish::a::task_result_fn::task_result_fn::task_result;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl ResidentCore {
    /// Reads the task result and drops any write plan left by a finished task.
    pub(crate) fn finish(
        &self,
        kind: TaskResultKind,
        task: &ResidentTaskHandle,
    ) -> Result<TaskResult, ResidentError> {
        let output = wait_task(task);
        self.plans.sweep();
        task_result(kind, output?).map_err(|e| ResidentErrorTask(e.to_string()))
    }
}

/// Blocks until `task` finishes and returns its final step output.
pub(crate) fn wait_task(task: &ResidentTaskHandle) -> Result<StepOutput, ResidentError> {
    match block_on(task.wait()) {
        Ok(output) => Ok(output.clone()),
        Err(Cancelled) => Err(ResidentErrorTask("cancelled".to_string())),
        Err(Failed(error)) => Err(ResidentErrorTask(error.to_string())),
    }
}
