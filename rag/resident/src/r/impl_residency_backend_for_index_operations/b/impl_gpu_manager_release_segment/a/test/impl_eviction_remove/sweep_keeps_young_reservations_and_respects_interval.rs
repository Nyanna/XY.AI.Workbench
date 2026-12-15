use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::set_expiry::set_expiry;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::time::Duration;

#[test]
fn sweep_keeps_young_reservations_and_respects_interval() {
    let w = writerSegment(4);
    let res = w.reserve(erefSegment(1), 1, None).unwrap();
    w.reserve(erefSegment(2), 1, None).unwrap();
    assert_eq!(w.pending_count(), 2);
    w.commit(&res, &done()).unwrap();
    set_expiry(&w, Duration::ZERO, Duration::from_secs(3600));
    w.reserve(erefSegment(3), 1, None).unwrap();
    assert_eq!(w.pending_count(), 2);
}
