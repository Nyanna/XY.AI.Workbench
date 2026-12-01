use crate::a::closed_gate::ClosedGate;
use std::sync::RwLock;
use std::sync::atomic::AtomicBool;

impl ClosedGate {
    pub(crate) fn new() -> Self {
        Self {
            gate: RwLock::new(()),
            closed: AtomicBool::new(false),
        }
    }
}
