use crate::a::entry_id::EntryId;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

/// Address assignment of an embedding: the entry lives in (segment, slot).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct EmbeddingWrite {
    pub(crate) entry: EntryId,
    pub(crate) segment: SegmentId,
    pub(crate) slot: SlotKernel,
}
