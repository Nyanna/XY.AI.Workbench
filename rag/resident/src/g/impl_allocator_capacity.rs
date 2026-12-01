use crate::f::allocator::Allocator;

impl Allocator {
    pub(crate) fn capacity(&self) -> u64 {
        self.capacity
    }
}
