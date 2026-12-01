use crate::a::entry_id::EntryId;
use crate::b::slot_ref::SlotRef;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;
use std::vec::Vec;

/// A processed GPU result for the index. `placed` names the slot that already holds the data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MirrorItem {
    pub(crate) id: EntryId,
    pub(crate) vector: Vec<u8>,
    pub(crate) meta: Vec<u8>,
    pub(crate) placed: Option<SlotRef>,
}
