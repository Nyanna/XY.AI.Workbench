use crate::a::arena_kind::ArenaKind;
use crate::a::arena_offset::ArenaOffset;
use crate::a::generation::Generation;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::marker::Copy;

/// Pointer-free region handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct RegionHandle {
    pub(crate) arena: ArenaKind,
    pub(crate) offset: ArenaOffset,
    pub(crate) len: u64,
    pub(crate) generation: Generation,
}

#[cfg(test)]
#[path = "test/region_handle.rs"]
mod tests;
