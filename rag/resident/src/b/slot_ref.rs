use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct SlotRef {
    pub(crate) segment: SegmentId,
    pub(crate) slot: SlotKernel,
}

#[cfg(test)]
#[path = "test/slot_ref.rs"]
mod tests;
