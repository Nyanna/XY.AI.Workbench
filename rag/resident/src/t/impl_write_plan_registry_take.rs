use crate::a::task_id::TaskId;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::write_plan_registry::WritePlanRegistry;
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

#[cfg(test)]
#[path = "test/impl_write_plan_registry_take.rs"]
mod tests;
