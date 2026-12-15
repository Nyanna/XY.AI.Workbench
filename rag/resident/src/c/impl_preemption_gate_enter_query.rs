use crate::a::preemption_gate::PreemptionGate;
use crate::b::query_guard::QueryGuard;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl PreemptionGate {
    /// Registers a waiting or running query task until the guard is dropped.
    pub(crate) fn enter_query(&self) -> QueryGuard<'_> {
        self.waiting_queries.fetch_add(1, SeqCst);
        QueryGuard { gate: self }
    }
}
