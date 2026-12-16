use std::sync::atomic::Ordering::SeqCst;
use crate::a::closed_gate::ClosedGate;

impl ClosedGate {
    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(SeqCst)
    }
}
