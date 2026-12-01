use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use std::convert::From;

impl From<AllocatorError> for BackendErrorMemory {
    fn from(e: AllocatorError) -> Self {
        match e {
            AllocatorError::OutOfMemory { arena, requested, free } => {
                BackendErrorMemory::OutOfMemory {
                    arena,
                    requested,
                    free,
                }
            }
            AllocatorError::AllocationFailed => BackendErrorMemory::AllocationFailed,
            AllocatorError::StaleRegion => BackendErrorMemory::StaleRegion,
        }
    }
}
