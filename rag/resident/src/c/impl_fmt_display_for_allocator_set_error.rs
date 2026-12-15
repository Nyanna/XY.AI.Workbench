use crate::b::allocator_set_error::AllocatorSetError;
use crate::a::arena_kind::ArenaKind;
use std::fmt;
use crate::b::allocator_set_error::AllocatorSetError::DuplicateArena;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for AllocatorSetError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            DuplicateArena(kind) => {
                write!(f, "duplicate arena in allocator set: {kind:?}")
            }
        }
    }
}
