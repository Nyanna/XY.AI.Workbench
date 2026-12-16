use crate::a::arena_kind::ArenaKind;
use crate::b::free_error::FreeError;
use std::fmt;

impl fmt::Display for FreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FreeError::ForeignArena { expected, found } => {
                write!(f, "region belongs to arena {found:?}, expected {expected:?}")
            }
            FreeError::UnknownRegion => write!(f, "unknown region"),
            FreeError::AlreadyFreed => write!(f, "region already freed"),
            FreeError::Mismatch => {
                write!(f, "region does not match the current allocation")
            }
        }
    }
}
