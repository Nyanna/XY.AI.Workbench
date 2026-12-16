use crate::a::centroid_id::CentroidId;
use crate::b::entry_ref::EntryRef;
use crate::c::reservation::Reservation;
use crate::f::segment_writer::SegmentWriter;
use crate::d::write_error::WriteError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_segment::erefSegment;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::writer_segment::writerSegment;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn reserve_error_order_and_no_side_effects() {
    let w = writerSegment(1);
    assert_eq!(
        w.reserve(erefSegment(1), 70_000, Some(CentroidId(u32::MAX))).err(),
        Some(WriteError::InvalidCentroid)
    );
    assert_eq!(
        w.reserve(erefSegment(1), 65_536, None).err(), Some(WriteError::TokensOutOfRange {
        tokens : 65_536 })
    );
    assert_eq!(
        w.reserve(erefSegment(1), 33, None).err(), Some(WriteError::TokensExceedClass { tokens :
        33, max : 32 })
    );
    assert_eq!(w.used_slots(), 0);
    assert_eq!(w.pending_count(), 0);
    w.reserve(erefSegment(1), 32, None).unwrap();
    assert_eq!(
        w.reserve(erefSegment(2), 33, None).err(), Some(WriteError::TokensExceedClass { tokens :
        33, max : 32 })
    );
    assert_eq!(w.reserve(erefSegment(2), 1, None).err(), Some(WriteError::NoFreeSlot));
    assert_eq!(w.used_slots(), 1);
}
