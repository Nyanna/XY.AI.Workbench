use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::c::mock_event_control::MockEventControl;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn commit_not_ready_and_event_error_keep_reservation() {
    let w = writerSegment(2);
    let res = w.reserve(erefSegment(1), 1, None).unwrap();
    let (ev, ctl) = Event::mock();
    assert_eq!(w.commit(& res, & ev).err(), Some(WriteError::NotReady));
    assert!(! w.states().is_valid(res.slot));
    ctl.fail("boom");
    assert!(matches!(w.commit(& res, & ev), Err(WriteError::Event(_))));
    assert_eq!(w.pending_count(), 1);
    ctl.reset();
    ctl.complete();
    w.commit(&res, &ev).unwrap();
    assert!(w.states().is_valid(res.slot));
}
