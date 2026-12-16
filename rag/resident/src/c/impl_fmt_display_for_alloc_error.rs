use crate::b::alloc_error::AllocError::ArenaNotCreated;
use crate::b::alloc_error::AllocError::OutOfSpace;
use crate::b::alloc_error::AllocError::ZeroLength;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use std::fmt;

impl Display for AllocError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            OutOfSpace { arena, requested, free } => {
                write!(
                    f,
                    "out of space in arena {arena:?}: requested {requested} bytes, {free} free"
                )
            }
            ArenaNotCreated { arena } => {
                write!(f, "arena {arena:?} has not been created")
            }
            ZeroLength => write!(f, "zero-length allocation"),
        }
    }
}
