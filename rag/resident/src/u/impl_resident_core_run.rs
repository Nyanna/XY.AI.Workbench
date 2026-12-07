use crate::a::task_params::TaskParams;
use crate::c::task_result::TaskResult;
use crate::t::resident_engine_error::resident_engine_error;
use crate::t::resident_error::ResidentError;
use crate::t::resident_task::ResidentTask;
use crate::t::task_result::task_result;
use crate::t::wait_task::wait_task;
use crate::u::resident_core::ResidentCore;
use std::default::Default;
use std::result::Result;
use std::string::ToString;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::task_result_kind::TaskResultKind;
impl ResidentCore {
    pub(crate) fn run(&self, task: ResidentTask) -> Result<TaskResult, ResidentError> {
        let (kind, task) = self.enqueue(task)?;
        self.finish(kind, &task)
    }
    pub(crate) fn enqueue(
        &self,
        task: ResidentTask,
    ) -> Result<(TaskResultKind, ResidentTaskHandle), ResidentError> {
        let kind = task.result_kind(self.dimension);
        let handle = self
            .engine
            .enqueue(task, TaskParams::default())
            .map_err(resident_engine_error)?;
        Ok((kind, handle))
    }
    /// Reads the task result and drops any write plan left by a finished task.
    pub(crate) fn finish(
        &self,
        kind: TaskResultKind,
        task: &ResidentTaskHandle,
    ) -> Result<TaskResult, ResidentError> {
        let output = wait_task(task);
        self.plans.sweep();
        task_result(kind, output?).map_err(|e| ResidentError::Task(e.to_string()))
    }
}
