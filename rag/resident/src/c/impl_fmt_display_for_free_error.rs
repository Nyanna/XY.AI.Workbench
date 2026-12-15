use crate::a::arena_kind::ArenaKind;
use crate::b::free_error::FreeError;
use std::fmt;
use crate::b::free_error::FreeError::AlreadyFreed;
use crate::b::free_error::FreeError::ForeignArena;
use crate::b::free_error::FreeError::Mismatch;
use crate::b::free_error::FreeError::UnknownRegion;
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
