use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_segment::viewSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn rebuild_requires_no_pending_commits() {
    let w = writerSegment(3);
    let res = w.reserve(erefSegment(1), 1, None).unwrap();
    assert!(matches!(w.rebuild(viewSegment(3), Addr(0)), Err(WriteError::Busy)));
    let (ev, _ctl) = Event::mock();
    w.commit_deferred(&res, ev).unwrap();
    assert!(matches!(w.rebuild(viewSegment(3), Addr(0)), Err(WriteError::Busy)));
}
