use crate::a::cycle_guard::CycleGuard;
use crate::b::cycle_observer::CycleObserver;
use crate::a::index_id::IndexId;
use crate::a::tracing_cycle_observer::TracingCycleObserver;
use std::boxed::Box;
use tracing::info_span;

impl CycleObserver for TracingCycleObserver {
    fn enter(&self, index_id: &IndexId, cycle: &str) -> Box<dyn CycleGuard> {
        Box::new(
            tracing::info_span!("index_cycle", index_id = % index_id, cycle = % cycle)
                .entered(),
        )
    }
}
