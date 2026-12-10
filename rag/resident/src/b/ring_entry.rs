use crate::a::entry_id::EntryId;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// An entry of the RAM index that has a slot in the VRAM mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RingEntry {
    pub(crate) entry: EntryId,
    /// Global slot of the entry in the segment table.
    pub(crate) slot: u32,
    /// Stamp of the vector the slot holds.
    pub(crate) resident: Stamp,
    /// The RAM index holds a newer stamp than the slot.
    pub(crate) stale: bool,
}
