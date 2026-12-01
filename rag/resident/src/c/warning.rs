use crate::b::entry_ref::EntryRef;
use crate::b::slot_ref::SlotRef;
use crate::a::update_kind::UpdateKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Warning {
    /// The segment of the target slot is not present in the map.
    UnmappedTarget { entry: EntryRef, slot: SlotRef, kind: UpdateKind },
    /// Bind refused (slot out of range or occupied by another entry); not applied.
    BindRejected { entry: EntryRef, slot: SlotRef },
}
