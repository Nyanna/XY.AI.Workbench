use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::c::task_result::TaskResult;
use crate::a::task_result_kind::TaskResultKind;
use std::result::Result;

impl ResidentCore {
    pub(crate) fn run(&self, task: ResidentTask) -> Result<TaskResult, ResidentError> {
        let (kind, task) = self.enqueue(task)?;
        self.finish(kind, &task)
    }
}
