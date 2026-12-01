use crate::b::allocator_set_error::AllocatorSetError;
use crate::a::arena_kind::ArenaKind;
use std::fmt;

impl fmt::Display for AllocatorSetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AllocatorSetError::DuplicateArena(kind) => {
                write!(f, "duplicate arena in allocator set: {kind:?}")
            }
        }
    }
}
