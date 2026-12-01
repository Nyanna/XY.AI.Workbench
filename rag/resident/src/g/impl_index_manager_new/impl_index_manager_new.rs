use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::a::tracing_cycle_observer::TracingCycleObserver;
use std::sync::Arc;

impl IndexManager {
    pub(crate) fn new(index_id: IndexId) -> Self {
        Self::with_observer(index_id, Arc::new(TracingCycleObserver))
    }
}
