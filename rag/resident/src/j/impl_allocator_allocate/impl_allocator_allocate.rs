use crate::b::alloc_error::AllocError;
use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::region_handle::RegionHandle;
use std::result::Result;

impl Allocator {
    /// Reaps completed deferred frees first, then allocates.
    pub(crate) fn allocate(&self, len: u64) -> Result<RegionHandle, AllocatorError> {
        self.reap();
        self.bookkeeping
            .allocate(self.arena, len)
            .map_err(|e| match e {
                AllocError::OutOfSpace { requested, free, .. } => {
                    AllocatorError::OutOfMemory {
                        arena: self.arena,
                        requested,
                        free,
                    }
                }
                AllocError::ArenaNotCreated { .. } | AllocError::ZeroLength => {
                    AllocatorError::AllocationFailed
                }
            })
    }
}

#[cfg(test)]
#[path = "test/impl_allocator_allocate.rs"]
mod tests;
