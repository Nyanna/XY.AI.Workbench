use crate::a::addr::Addr;
use crate::d::compaction_plan::CompactionPlan;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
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
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_segment::viewSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn rebuild_creates_reservations_and_leaves_old_writer_untouched() {
    let w = writerSegment(5);
    insert(&w, 1, 1);
    insert(&w, 2, 2);
    insert(&w, 3, 3);
    assert!(w.tombstone(erefSegment(2)));
    let before = w.compaction_plan();
    let (nw, reservations) = w.rebuild(viewSegment(4), Addr(1 << 24)).unwrap();
    assert_eq!(w.compaction_plan(), before);
    assert_eq!(w.used_slots(), 3);
    assert_eq!(w.pending_count(), 0);
    assert_eq!(w.resolve(SlotKernel(1)), Some(erefSegment(2)));
    assert!(w.states().is_valid(SlotKernel(0)));
    assert_eq!(reservations.len(), 2);
    assert_eq!(reservations[0].0, SlotKernel(0));
    assert_eq!(reservations[1].0, SlotKernel(2));
    assert_eq!(reservations[0].1.slot, SlotKernel(0));
    assert_eq!(reservations[1].1.slot, SlotKernel(1));
    assert_eq!(reservations[1].1.entry, erefSegment(3));
    assert_eq!(reservations[1].1.tokens, 3);
    assert_eq!(nw.used_slots(), 2);
    assert_eq!(nw.pending_count(), 2);
    assert_eq!(nw.states().valid_count(), 0);
    assert_eq!(nw.resolve(SlotKernel(0)), None);
    assert_eq!(
        w.commit(& reservations[0].1, & done()).err(),
        Some(WriteError::ForeignReservation)
    );
    for (_, res) in &reservations {
        nw.commit(res, &done()).unwrap();
    }
    assert_eq!(nw.states().valid_count(), 2);
    assert_eq!(nw.assignment().slot_of_entry(erefSegment(3)), Some(SlotKernel(1)));
    assert_eq!(nw.slot_info(SlotKernel(0)).unwrap().write_no, 1);
    assert_eq!(nw.slot_info(SlotKernel(1)).unwrap().write_no, 2);
    assert_eq!(nw.free_slots(), 2);
}
