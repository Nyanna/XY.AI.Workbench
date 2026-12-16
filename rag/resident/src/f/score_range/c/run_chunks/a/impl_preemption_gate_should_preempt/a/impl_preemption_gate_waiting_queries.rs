use std::sync::atomic::Ordering::SeqCst;
use crate::a::preemption_gate::PreemptionGate;

impl PreemptionGate {
    pub(crate) fn waiting_queries(&self) -> usize {
        self.waiting_queries.load(SeqCst)
    }
}
