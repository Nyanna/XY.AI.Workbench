use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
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
fn tombstone_hides_entry_and_is_idempotent() {
    let w = writerSegment(3);
    let slot = insert(&w, 1, 4);
    assert!(w.tombstone(erefSegment(1)));
    assert!(! w.states().is_valid(slot));
    assert_eq!(w.assignment().slot_of_entry(erefSegment(1)), None);
    assert_eq!(w.resolve(slot), Some(erefSegment(1)));
    assert!(! w.tombstone(erefSegment(1)));
    assert!(! w.tombstone(erefSegment(99)));
    let again = w.reserve(erefSegment(1), 2, None).unwrap();
    w.commit(&again, &done()).unwrap();
    assert_eq!(w.assignment().slot_of_entry(erefSegment(1)), Some(again.slot));
    assert_eq!(w.resolve(slot), Some(erefSegment(1)));
}
