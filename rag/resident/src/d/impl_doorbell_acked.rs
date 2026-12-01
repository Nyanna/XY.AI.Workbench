use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use std::sync::atomic::Ordering;

impl Doorbell {
    /// Current acked value, for diagnostics.
    pub(crate) fn acked(&self) -> u64 {
        self.acked.load(Ordering::Acquire)
    }
}
