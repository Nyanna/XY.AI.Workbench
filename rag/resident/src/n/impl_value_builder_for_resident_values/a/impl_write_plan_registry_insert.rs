use crate::b::index_write_request::IndexWriteRequest;
use crate::h::pending_write_plan::PendingWritePlan;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::clone::Clone;
use std::option::Option;
use std::sync::PoisonError;

impl WritePlanRegistry {
    /// Returns the plan this one replaces.
    pub(crate) fn insert(
        &self,
        id: TaskId,
        task: &ResidentTaskHandle,
        request: IndexWriteRequest,
    ) -> Option<IndexWriteRequest> {
        let pending = PendingWritePlan { request, task: task.clone() };
        self.plans
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(id, pending)
            .map(|old| old.request)
    }
}
