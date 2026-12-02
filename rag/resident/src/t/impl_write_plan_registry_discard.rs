use crate::a::task_id::TaskId;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::sync::PoisonError;

impl WritePlanRegistry {
    /// Drops the plan of a failed task. `false`: there was none.
    pub(crate) fn discard(&self, id: TaskId) -> bool {
        self.plans.lock().unwrap_or_else(PoisonError::into_inner).remove(&id).is_some()
    }
}

#[cfg(test)]
#[path = "test/impl_write_plan_registry_discard.rs"]
mod tests;
