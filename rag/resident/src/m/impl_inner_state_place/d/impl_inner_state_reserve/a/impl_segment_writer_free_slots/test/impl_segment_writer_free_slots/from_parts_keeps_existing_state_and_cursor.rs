use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_segment::viewSegment;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn from_parts_keeps_existing_state_and_cursor() {
    let v = viewSegment(4);
    let states = Arc::new(SlotStates::new(&v));
    let assignment = Arc::new(SlotAssignment::fixed(&v, Addr(0)).unwrap());
    assignment.bind(SlotKernel(0), erefSegment(1)).unwrap();
    states.set_filled(SlotKernel(0), 3).unwrap();
    let w = SegmentWriter::from_parts(v, states, assignment, 2, 10).unwrap();
    assert_eq!(w.used_slots(), 2);
    assert_eq!(w.free_slots(), 2);
    assert!(w.states().is_valid(SlotKernel(0)));
    let res = w.reserve(erefSegment(2), 1, None).unwrap();
    assert_eq!(res.slot, SlotKernel(2));
    w.commit(&res, &done()).unwrap();
    assert_eq!(w.slot_info(SlotKernel(2)).unwrap().write_no, 10);
    assert_eq!(w.slot_info(SlotKernel(0)).unwrap().write_no, 0);
}
