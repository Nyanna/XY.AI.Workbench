use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;

pub(crate) fn slot(n: u32) -> SlotRef {
    SlotRef {
        segment: SegmentId(0),
        slot: SlotKernel(n),
    }
}
