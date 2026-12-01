use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::h::impl_segment_writer_slot_info::a::slot_info::SlotInfo;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::insert::insert;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn update_hides_old_slot_but_keeps_it_resolvable() {
    let w = writerSegment(3);
    let old = insert(&w, 1, 4);
    let res = w.reserve(erefSegment(1), 6, None).unwrap();
    assert!(w.states().is_valid(old));
    w.commit(&res, &done()).unwrap();
    assert!(! w.states().is_valid(old));
    assert!(w.states().is_valid(res.slot));
    assert_eq!(w.assignment().slot_of_entry(erefSegment(1)), Some(res.slot));
    assert_eq!(w.assignment().lookup(old), None);
    assert_eq!(w.resolve(old), Some(erefSegment(1)));
    assert_eq!(w.resolve(res.slot), Some(erefSegment(1)));
    let info = w.slot_info(old).unwrap();
    assert!(! info.valid);
    assert_eq!(info.tokens, 0);
    assert_eq!(info.write_no, 1);
    assert_eq!(w.slot_info(res.slot).unwrap().write_no, 2);
    assert_eq!(w.states().valid_count(), 1);
}
