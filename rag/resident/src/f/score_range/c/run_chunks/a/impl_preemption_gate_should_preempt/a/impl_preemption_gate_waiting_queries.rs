use crate::a::preemption_gate::PreemptionGate;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl PreemptionGate {
    pub(crate) fn waiting_queries(&self) -> usize {
        self.waiting_queries.load(SeqCst)
    }
}
