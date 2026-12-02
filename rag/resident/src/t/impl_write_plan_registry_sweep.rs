use crate::a::task_state::TaskState;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::cmp::PartialEq;
use std::sync::PoisonError;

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
                state != TaskState::Completed && state != TaskState::Cancelled
            });
        before - plans.len()
    }
}

#[cfg(test)]
#[path = "test/impl_write_plan_registry_sweep.rs"]
mod tests;
