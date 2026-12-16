use crate::a::addr::Addr;
use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::c::reservation::Reservation;
use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_kernel::SlotKernel;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::insert::insert;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::set_expiry::set_expiry;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_segment::viewSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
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
