use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

/// Read-only source of document vectors.
pub(crate) trait DocSource: Send + Sync {
    fn dim(&self) -> u32;
    /// Unknown segment yields 0.
    fn slot_count(&self, segment: SegmentId) -> u32;
    /// `None` for an unknown segment or `slot >= slot_count`.
    fn slot_offset(&self, segment: SegmentId, slot: SlotKernel) -> Option<u64>;
    /// Vectors of the valid tokens (`tokens * dim` values, row-major); `None` when absent.
    fn slot_vectors(&self, segment: SegmentId, slot: SlotKernel) -> Option<&[f32]>;
}
