use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;

pub(crate) fn sref(segment: u64, slot: u32) -> SlotRef {
    SlotRef {
        segment: SegmentId(segment),
        slot: SlotKernel(slot),
    }
}
