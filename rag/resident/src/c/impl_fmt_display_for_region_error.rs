use crate::a::arena_kind::ArenaKind;
use crate::b::region_error::RegionError;
use std::fmt;
use crate::b::region_error::RegionError::ArenaMismatch;
use crate::b::region_error::RegionError::OutOfBounds;
use crate::b::region_error::RegionError::Overflow;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for RegionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Overflow => write!(f, "region offset + length overflows u64"),
            OutOfBounds { offset, len, capacity } => write!(
                f,
                "region [offset {offset}, len {len}) exceeds arena capacity {capacity}"
            ),
            ArenaMismatch { handle, arena } => write!(
                f,
                "arena mismatch: handle refers to {handle:?}, got {arena:?}"
            ),
        }
    }
}
