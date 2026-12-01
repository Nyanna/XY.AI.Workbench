use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use std::collections::HashSet;
use std::iter::IntoIterator;
use std::iter::Iterator;

#[test]
fn slot_refs_are_hashable() {
    let set: HashSet<SlotRef> = [
        SlotRef {
            segment: SegmentId(1),
            slot: SlotKernel(1),
        },
        SlotRef {
            segment: SegmentId(1),
            slot: SlotKernel(1),
        },
    ]
        .into_iter()
        .collect();
    assert_eq!(set.len(), 1);
}
