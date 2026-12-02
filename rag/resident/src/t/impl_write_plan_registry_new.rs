use crate::t::write_plan_registry::WritePlanRegistry;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;

impl WritePlanRegistry {
    pub(crate) fn new() -> Self {
        Self { plans: Arc::new(Mutex::new(HashMap::new())) }
    }
}
