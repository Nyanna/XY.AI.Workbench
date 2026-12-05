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

impl ResidentCore {
    /// Runs `task` to its end and reads its result; drops write plans left by finished tasks.
    pub(crate) fn run(&self, task: ResidentTask) -> Result<TaskResult, ResidentError> {
        let kind = task.result_kind(self.dimension);
        let handle = self
            .engine
            .enqueue(task, TaskParams::default())
            .map_err(resident_engine_error)?;
        let output = wait_task(&handle);
        self.plans.sweep();
        task_result(kind, output?).map_err(|e| ResidentError::Task(e.to_string()))
    }
}
