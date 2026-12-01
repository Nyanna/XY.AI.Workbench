use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use std::convert::AsRef;
use std::option::Option;

impl AllocatorSet {
    pub(crate) fn allocator(&self, arena: ArenaKind) -> Option<&Allocator> {
        self.allocators.get(&arena).map(|a| a.as_ref())
    }
}
