use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use std::convert::From;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::b::allocator_error::AllocatorError::OutOfMemory;

#[test]
fn allocator_errors_map_one_to_one() {
    let oom = OutOfMemory {
        arena: Weights,
        requested: 5,
        free: 3,
    };
    assert_eq!(
        BackendErrorMemory::from(oom), BackendErrorMemory::OutOfMemory { arena : ArenaKind::Weights,
        requested : 5, free : 3 }
    );
    assert_eq!(
        BackendErrorMemory::from(AllocatorError::AllocationFailed),
        BackendErrorMemory::AllocationFailed
    );
    assert_eq!(
        BackendErrorMemory::from(AllocatorError::StaleRegion), BackendErrorMemory::StaleRegion
    );
}
