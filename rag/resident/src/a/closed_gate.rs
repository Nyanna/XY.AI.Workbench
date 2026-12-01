use std::sync::RwLock;
use std::sync::atomic::AtomicBool;

pub(crate) struct ClosedGate {
    pub(crate) gate: RwLock<()>,
    pub(crate) closed: AtomicBool,
}
