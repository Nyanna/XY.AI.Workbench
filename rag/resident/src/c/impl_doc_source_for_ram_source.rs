use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use std::convert::TryFrom;
use std::option::Option;

impl DocSource for RamSource {
    fn dim(&self) -> u32 {
        self.dim
    }

    fn slot_count(&self, segment: SegmentId) -> u32 {
        self.segments
            .get(&segment)
            .map_or(0, |s| u32::try_from(s.len()).unwrap_or(u32::MAX))
    }

    fn slot_offset(&self, segment: SegmentId, slot: SlotKernel) -> Option<u64> {
        self.offsets.get(&segment)?.get(slot.0 as usize).copied()
    }

    fn slot_vectors(&self, segment: SegmentId, slot: SlotKernel) -> Option<&[f32]> {
        self.segments.get(&segment)?.get(slot.0 as usize)?.as_deref()
    }
}
