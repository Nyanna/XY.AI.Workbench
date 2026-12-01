use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::insert::insert;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::set_expiry::set_expiry;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_segment::viewSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn full_segment_sweeps_so_rebuild_can_proceed() {
    let w = writerSegment(2);
    insert(&w, 1, 1);
    let _lost = w.reserve(erefSegment(2), 1, None).unwrap();
    set_expiry(&w, Duration::ZERO, Duration::ZERO);
    assert_eq!(w.reserve(erefSegment(3), 1, None).err(), Some(WriteError::NoFreeSlot));
    assert_eq!(w.pending_count(), 0);
    let (nw, reservations) = w.rebuild(viewSegment(2), Addr(0)).unwrap();
    assert_eq!(reservations.len(), 1);
    assert_eq!(nw.used_slots(), 1);
}
