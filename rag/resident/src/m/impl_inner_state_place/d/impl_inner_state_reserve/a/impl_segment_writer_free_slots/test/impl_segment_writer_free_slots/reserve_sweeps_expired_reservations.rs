use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::done_fn::done;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::set_expiry::set_expiry;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn reserve_sweeps_expired_reservations() {
    let w = writerSegment(4);
    set_expiry(&w, Duration::ZERO, Duration::ZERO);
    let stale = w.reserve(erefSegment(1), 1, None).unwrap();
    assert_eq!(w.pending_count(), 1);
    let fresh = w.reserve(erefSegment(2), 1, None).unwrap();
    assert_eq!(w.pending_count(), 1);
    assert_eq!(
        w.commit(& stale, & done()).err(), Some(WriteError::NotReserved { slot : stale
        .slot })
    );
    assert_eq!(w.used_slots(), 2);
    assert_eq!(fresh.slot, SlotKernel(1));
    assert!(! w.states().is_valid(stale.slot));
    assert_eq!(w.resolve(stale.slot), None);
}
