use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use std::cmp::PartialOrd;

#[test]
fn slot_refs_order_by_segment_then_slot() {
    let a = SlotRef {
        segment: SegmentId(1),
        slot: SlotKernel(9),
    };
    let b = SlotRef {
        segment: SegmentId(2),
        slot: SlotKernel(0),
    };
    let c = SlotRef {
        segment: SegmentId(2),
        slot: SlotKernel(1),
    };
    assert!(a < b);
    assert!(b < c);
}
