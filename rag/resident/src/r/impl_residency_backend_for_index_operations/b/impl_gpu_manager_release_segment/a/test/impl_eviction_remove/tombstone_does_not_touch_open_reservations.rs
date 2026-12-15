use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::insert::insert;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn tombstone_does_not_touch_open_reservations() {
    let w = writerSegment(3);
    let res = w.reserve(erefSegment(1), 1, None).unwrap();
    assert!(! w.tombstone(erefSegment(1)));
    assert_eq!(w.pending_count(), 1);
    w.commit(&res, &done()).unwrap();
    assert!(w.states().is_valid(res.slot));
    let slot = insert(&w, 2, 1);
    let upd = w.reserve(erefSegment(2), 1, None).unwrap();
    assert!(w.tombstone(erefSegment(2)));
    assert!(! w.states().is_valid(slot));
    w.commit(&upd, &done()).unwrap();
    assert!(w.states().is_valid(upd.slot));
    assert_eq!(w.assignment().slot_of_entry(erefSegment(2)), Some(upd.slot));
}
