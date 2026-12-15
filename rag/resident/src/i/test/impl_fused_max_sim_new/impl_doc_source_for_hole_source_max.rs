use crate::b::doc_source::DocSource;
use crate::i::impl_fused_max_sim_new::tests::hole_source_max::HoleSourceMax;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option::None;
use std::option::Option;

impl DocSource for HoleSourceMax {
    fn dim(&self) -> u32 {
        self.0.dim()
    }

    fn slot_count(&self, s: SegmentId) -> u32 {
        self.0.slot_count(s)
    }

    fn slot_offset(&self, s: SegmentId, slot: SlotKernel) -> Option<u64> {
        if slot.0 == 1 { None } else { self.0.slot_offset(s, slot) }
    }

    fn slot_vectors(&self, s: SegmentId, slot: SlotKernel) -> Option<&[f32]> {
        self.0.slot_vectors(s, slot)
    }
}
