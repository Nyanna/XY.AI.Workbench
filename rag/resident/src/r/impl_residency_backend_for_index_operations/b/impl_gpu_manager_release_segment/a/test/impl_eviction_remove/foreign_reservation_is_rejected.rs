use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::d::event::Event;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::done_fn::done;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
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
