use crate::a::task_id::TaskId;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::pending_write_plan::PendingWritePlan;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::write_plan_registry::WritePlanRegistry;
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
