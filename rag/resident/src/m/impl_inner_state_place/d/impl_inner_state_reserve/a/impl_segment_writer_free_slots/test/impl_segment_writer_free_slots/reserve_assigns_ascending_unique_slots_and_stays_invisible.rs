use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::eref_segment::erefSegment;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::writer_segment::writerSegment;
use std::convert::From;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn reserve_assigns_ascending_unique_slots_and_stays_invisible() {
    let w = writerSegment(3);
    let a = w.reserve(erefSegment(1), 2, Some(CentroidId(7))).unwrap();
    let b = w.reserve(erefSegment(2), 0, None).unwrap();
    assert_eq!((a.slot, b.slot), (SlotKernel(0), SlotKernel(1)));
    assert_eq!(a.tokens, 2);
    assert_eq!(a.centroid, Some(CentroidId(7)));
    let asg = w.assignment();
    assert_eq!(a.addr, asg.device_addr(SlotKernel(0)).unwrap());
    assert_eq!(a.target, asg.byte_range(SlotKernel(0)).unwrap());
    assert_eq!(a.target.end - a.target.start, u64::from(w.view().slot_bytes()));
    assert!(! w.states().is_valid(a.slot));
    assert_eq!(asg.lookup(a.slot), None);
    assert_eq!(asg.slot_of_entry(erefSegment(1)), None);
    assert_eq!(w.used_slots(), 2);
    assert_eq!(w.free_slots(), 1);
    assert_eq!(w.pending_count(), 2);
    assert_eq!(w.resolve(a.slot), None);
}
