use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::f::segment_writer::SegmentWriter;
use crate::c::slot_error::SlotError;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn slot_info_bounds_and_untouched_slots() {
    let w = writerSegment(2);
    assert!(
        matches!(w.slot_info(SlotKernel(2)), Err(WriteError::Slot(SlotError::SlotOutOfRange {
        slot : 2, count : 2 })))
    );
    assert_eq!(
        w.slot_info(SlotKernel(1)).unwrap(), SlotInfo { valid : false, tokens : 0, write_no :
        0, centroid : None, }
    );
    assert_eq!(w.resolve(SlotKernel(9)), None);
}
