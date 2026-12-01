use crate::a::arena_kind::ArenaKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RegionError {
    /// `offset + len` overflows `u64`.
    Overflow,
    /// Region does not lie completely within the arena.
    OutOfBounds { offset: u64, len: u64, capacity: u64 },
    /// Handle arena kind differs from the supplied arena.
    ArenaMismatch { handle: ArenaKind, arena: ArenaKind },
}

#[cfg(test)]
#[path = "test/region_error.rs"]
mod tests;
