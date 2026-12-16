use std::sync::atomic::Ordering::SeqCst;
use crate::a::preemption_gate::PreemptionGate;
use crate::b::query_guard::QueryGuard;
use std::ops::Drop;

impl Drop for QueryGuard<'_> {
    fn drop(&mut self) {
        self.gate.waiting_queries.fetch_sub(1, SeqCst);
    }
}
