use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::set_expiry::set_expiry;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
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
