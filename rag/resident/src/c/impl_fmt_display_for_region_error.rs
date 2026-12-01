use crate::a::arena_kind::ArenaKind;
use crate::b::region_error::RegionError;
use std::fmt;

impl fmt::Display for RegionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegionError::Overflow => write!(f, "region offset + length overflows u64"),
            RegionError::OutOfBounds { offset, len, capacity } => write!(
                f,
                "region [offset {offset}, len {len}) exceeds arena capacity {capacity}"
            ),
            RegionError::ArenaMismatch { handle, arena } => write!(
                f,
                "arena mismatch: handle refers to {handle:?}, got {arena:?}"
            ),
        }
    }
}
