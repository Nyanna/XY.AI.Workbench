use crate::t::write_plan_registry::WritePlanRegistry;
use std::sync::PoisonError;

impl WritePlanRegistry {
    pub(crate) fn len(&self) -> usize {
        self.plans.lock().unwrap_or_else(PoisonError::into_inner).len()
    }
}
