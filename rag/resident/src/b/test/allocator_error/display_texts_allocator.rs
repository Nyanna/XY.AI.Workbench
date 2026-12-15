use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use std::string::ToString;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::b::allocator_error::AllocatorError::OutOfMemory;

#[test]
fn display_textsAllocator() {
    assert_eq!(
        AllocatorError::AllocationFailed.to_string(), "Allokation fehlgeschlagen"
    );
    assert_eq!(AllocatorError::StaleRegion.to_string(), "stale Region");
    let oom = OutOfMemory {
        arena: Weights,
        requested: 5,
        free: 3,
    };
    assert!(oom.to_string().contains("requested 5"));
}
