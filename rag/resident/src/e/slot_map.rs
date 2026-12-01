use crate::d::addr_layout::AddrLayout;
use crate::a::entry_id::EntryId;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Slot assignment: layout plus one entry id per slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SlotMap {
    pub(crate) layout: AddrLayout,
    pub(crate) ids: Vec<EntryId>,
}

#[cfg(test)]
#[path = "test/slot_map.rs"]
mod tests;
