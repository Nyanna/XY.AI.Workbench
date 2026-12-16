use crate::a::preemption_gate::PreemptionGate;
use std::sync::atomic::Ordering;

impl PreemptionGate {
    pub(crate) fn waiting_queries(&self) -> usize {
        self.waiting_queries.load(Ordering::SeqCst)
    }
}
