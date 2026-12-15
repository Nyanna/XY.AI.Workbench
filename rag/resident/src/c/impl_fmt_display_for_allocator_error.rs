use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use std::fmt;
use crate::b::allocator_error::AllocatorError::AllocationFailed;
use crate::b::allocator_error::AllocatorError::OutOfMemory;
use crate::b::allocator_error::AllocatorError::StaleRegion;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for AllocatorError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            OutOfMemory { arena, requested, free } => {
                write!(
                    f,
                    "out of memory in arena {arena:?}: requested {requested}, free {free}"
                )
            }
            AllocationFailed => f.write_str("Allokation fehlgeschlagen"),
            StaleRegion => f.write_str("stale Region"),
        }
    }
}
