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
use crate::a::resident_error::ResidentError::Task as ResidentErrorTask;
use std::result::Result;
use std::string::ToString;
use crate::q::impl_resident_core_finish::a::wait_task::wait_task_async;
use futures::executor::block_on;
impl ResidentCore {
    /// Reads the task result and drops any write plan left by a finished task.
    pub(crate) fn finish(
        &self,
        kind: TaskResultKind,
        task: &ResidentTaskHandle,
    ) -> Result<TaskResult, ResidentError> {
        block_on(self.finish_async(kind, task))
    }
    /// Awaits the task without blocking the thread, then reads its result like `finish`.
    pub(crate) async fn finish_async(
        &self,
        kind: TaskResultKind,
        task: &ResidentTaskHandle,
    ) -> Result<TaskResult, ResidentError> {
        let output = wait_task_async(task).await;
        self.plans.sweep();
        task_result(kind, output?).map_err(|e| ResidentErrorTask(e.to_string()))
    }
}
