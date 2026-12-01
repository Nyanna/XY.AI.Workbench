use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;

impl AllocatorSet {
    pub(crate) fn is_empty(&self) -> bool {
        self.allocators.is_empty()
    }
}
