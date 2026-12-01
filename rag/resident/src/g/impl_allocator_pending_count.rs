use crate::f::allocator::Allocator;
use crate::e::pending::Pending;
use crate::a::lock::lock;

impl Allocator {
    pub(crate) fn pending_count(&self) -> usize {
        lock(&self.pending).len()
    }
}
