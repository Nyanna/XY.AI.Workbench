use crate::h::pending_write_plan::PendingWritePlan;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::a::task_state::TaskState;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::cmp::PartialEq;
use std::sync::PoisonError;
use crate::a::task_state::TaskState::Cancelled;
use crate::a::task_state::TaskState::Completed;

impl WritePlanRegistry {
    /// Drops the plans of finished tasks and returns how many were dropped. The index write takes
    /// its plan before the task completes, so a finished task with a plan has failed or was
    /// cancelled on a path that does not know its task id.
    pub(crate) fn sweep(&self) -> usize {
        let mut plans = self.plans.lock().unwrap_or_else(PoisonError::into_inner);
        let before = plans.len();
        plans
            .retain(|_, pending| {
                let state = pending.task.state();
                state != Completed && state != Cancelled
            });
        before - plans.len()
    }
}
