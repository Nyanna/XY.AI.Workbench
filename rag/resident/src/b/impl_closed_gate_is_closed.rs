use crate::a::closed_gate::ClosedGate;
use std::sync::atomic::Ordering;

impl ClosedGate {
    pub(crate) fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }
}
