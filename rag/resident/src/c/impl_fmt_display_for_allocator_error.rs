use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use std::fmt;

impl fmt::Display for AllocatorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AllocatorError::OutOfMemory { arena, requested, free } => {
                write!(
                    f,
                    "out of memory in arena {arena:?}: requested {requested}, free {free}"
                )
            }
            AllocatorError::AllocationFailed => f.write_str("Allokation fehlgeschlagen"),
            AllocatorError::StaleRegion => f.write_str("stale Region"),
        }
    }
}
