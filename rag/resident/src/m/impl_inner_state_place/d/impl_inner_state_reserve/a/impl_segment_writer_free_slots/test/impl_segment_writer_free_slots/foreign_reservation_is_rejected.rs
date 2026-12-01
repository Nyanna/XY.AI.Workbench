use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn foreign_reservation_is_rejected() {
    let a = writerSegment(2);
    let b = writerSegment(2);
    let res = a.reserve(erefSegment(1), 1, None).unwrap();
    assert_eq!(b.commit(& res, & done()).err(), Some(WriteError::ForeignReservation));
    assert_eq!(
        b.commit_deferred(& res, done()).err(), Some(WriteError::ForeignReservation)
    );
    assert_eq!(b.pending_count(), 0);
    a.commit(&res, &done()).unwrap();
}
