use crate::b::alloc_error::AllocError;
use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::region_handle::RegionHandle;
use std::result::Result;
use crate::b::alloc_error::AllocError::ArenaNotCreated;
use crate::b::alloc_error::AllocError::OutOfSpace;
use crate::b::alloc_error::AllocError::ZeroLength;
use crate::b::allocator_error::AllocatorError::AllocationFailed;
use crate::b::allocator_error::AllocatorError::OutOfMemory;

impl Allocator {
    /// Reaps completed deferred frees first, then allocates.
    pub(crate) fn allocate(&self, len: u64) -> Result<RegionHandle, AllocatorError> {
        self.reap();
        self.bookkeeping
            .allocate(self.arena, len)
            .map_err(|e| match e {
                OutOfSpace { requested, free, .. } => {
                    OutOfMemory {
                        arena: self.arena,
                        requested,
                        free,
                    }
                }
                ArenaNotCreated { .. } | ZeroLength => {
                    AllocationFailed
                }
            })
    }
}

#[cfg(test)]
#[path = "test/impl_allocator_allocate.rs"]
mod tests;
