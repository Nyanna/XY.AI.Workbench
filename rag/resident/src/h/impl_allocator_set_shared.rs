use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

impl AllocatorSet {
    /// The set's own `Arc` for this arena (no second allocator is built).
    pub(crate) fn shared(&self, arena: ArenaKind) -> Option<Arc<Allocator>> {
        self.allocators.get(&arena).map(Arc::clone)
    }
}
