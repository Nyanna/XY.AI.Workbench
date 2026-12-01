use crate::a::cycle_guard::CycleGuard;
use crate::a::index_id::IndexId;
use std::boxed::Box;
use std::marker::Send;
use std::marker::Sync;

/// Receives the begin of each cycle run by the manager.
pub(crate) trait CycleObserver: Send + Sync {
    fn enter(&self, index_id: &IndexId, cycle: &str) -> Box<dyn CycleGuard>;
}
