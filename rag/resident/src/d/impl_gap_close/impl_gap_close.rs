use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::gap::Gap;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Release;

impl Gap<'_> {
    /// Publishes `acked = last` with Release; the gap is closed.
    pub(crate) fn close(mut self) {
        self.doorbell.acked.store(self.last, Release);
        self.closed = true;
    }
}
