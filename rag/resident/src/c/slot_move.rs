use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::a::slot_kernel::SlotKernel;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;
use std::option::Option;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SlotMove {
    pub(crate) from: SlotKernel,
    pub(crate) to: SlotKernel,
    pub(crate) entry: EntryRef,
    pub(crate) tokens: u32,
    pub(crate) centroid: Option<CentroidId>,
}
