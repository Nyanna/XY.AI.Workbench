use crate::a::closed_gate::ClosedGate;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl ClosedGate {
    pub(crate) fn close(&self) {
        let _exclusive = self.gate.write().unwrap_or_else(PoisonError::into_inner);
        self.closed.store(true, SeqCst);
    }
}
