use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use std::fmt;

impl fmt::Display for AllocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AllocError::OutOfSpace { arena, requested, free } => {
                write!(
                    f,
                    "out of space in arena {arena:?}: requested {requested} bytes, {free} free"
                )
            }
            AllocError::ArenaNotCreated { arena } => {
                write!(f, "arena {arena:?} has not been created")
            }
            AllocError::ZeroLength => write!(f, "zero-length allocation"),
        }
    }
}
