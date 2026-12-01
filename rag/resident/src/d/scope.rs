use crate::c::entry_set::EntrySet;
use crate::a::raw_entry_id::RawEntryId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::vec::Vec;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub(crate) enum Scope {
    All,
    /// Half-open ID range `[start, end)`; empty or reversed matches nothing.
    Range { start: RawEntryId, end: RawEntryId },
    Set(EntrySet),
    Subtree { root: u64 },
    Prefix { bytes: Vec<u8> },
    Centroid { count: u32, radius: Option<f32> },
}

#[cfg(test)]
#[path = "test/scope.rs"]
mod tests;
