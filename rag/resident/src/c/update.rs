use crate::b::entry_ref::EntryRef;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::a::update_kind::UpdateKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Update {
    pub(crate) entry: EntryRef,
    pub(crate) slot: SlotRef,
    pub(crate) stamp: Stamp,
    pub(crate) kind: UpdateKind,
}
