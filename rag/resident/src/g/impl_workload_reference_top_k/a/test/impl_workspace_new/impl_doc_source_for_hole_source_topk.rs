use crate::b::doc_source::DocSource;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::hole_source_topk::HoleSourceTopk;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use std::convert::From;
use std::option::Option::None;
use std::option::Option;

impl DocSource for HoleSourceTopk {
    fn dim(&self) -> u32 {
        1
    }

    fn slot_count(&self, _: SegmentId) -> u32 {
        3
    }

    fn slot_offset(&self, _: SegmentId, slot: SlotKernel) -> Option<u64> {
        (slot.0 != 1).then_some(u64::from(slot.0) * 4)
    }

    fn slot_vectors(&self, _: SegmentId, _: SlotKernel) -> Option<&[f32]> {
        None
    }
}
