use crate::b::index_write_request::IndexWriteRequest;
use crate::h::pending_write_plan::PendingWritePlan;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use std::option::Option;
use std::sync::PoisonError;

impl WritePlanRegistry {
    /// Hands the plan to the index write; a second call returns `None`.
    pub(crate) fn take(&self, id: TaskId) -> Option<IndexWriteRequest> {
        self.plans
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&id)
            .map(|pending| pending.request)
    }
}
