use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResidentReconcile {
    pub(crate) slot: SlotRef,
    pub(crate) stamp: Stamp,
}
