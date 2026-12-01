use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;
use std::collections::HashMap;
use std::sync::Arc;

/// Thread-safe; `Send + Sync`. Immutable after construction.
pub(crate) struct AllocatorSet {
    pub(crate) allocators: HashMap<ArenaKind, Arc<Allocator>>,
}

#[cfg(test)]
#[path = "test/allocator_set.rs"]
mod tests;
