use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use std::option::Option;

impl AllocatorSet {
    pub(crate) fn size_hint(&self, arena: ArenaKind) -> Option<u64> {
        self.allocator(arena).map(Allocator::capacity)
    }
}
