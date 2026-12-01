use crate::f::allocator::Allocator;
use crate::e::pending::Pending;
use crate::a::lock::lock;

impl Allocator {
    /// Frees all pending regions whose event has completed; returns how many were freed.
    pub(crate) fn reap(&self) -> usize {
        let mut pending = lock(&self.pending);
        self.reap_locked(&mut pending)
    }
}
