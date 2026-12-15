use crate::a::arena_kind::ArenaKind;
use crate::b::free_error::FreeError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for FreeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            ForeignArena { expected, found } => {
                write!(f, "region belongs to arena {found:?}, expected {expected:?}")
            }
            UnknownRegion => write!(f, "unknown region"),
            AlreadyFreed => write!(f, "region already freed"),
            Mismatch => {
                write!(f, "region does not match the current allocation")
            }
        }
    }
}
