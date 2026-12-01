use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;

#[test]
fn write_numbers_follow_application_order() {
    let w = writerSegment(3);
    let a = w.reserve(erefSegment(1), 1, None).unwrap();
    let b = w.reserve(erefSegment(2), 1, None).unwrap();
    w.commit(&b, &done()).unwrap();
    w.commit(&a, &done()).unwrap();
    assert_eq!(w.slot_info(b.slot).unwrap().write_no, 1);
    assert_eq!(w.slot_info(a.slot).unwrap().write_no, 2);
}
