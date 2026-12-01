#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::a::segment_id::SegmentId;

#[test]
fn unknown_segments_cannot_be_released() {
    let f = FixtureFixture::new();
    let err = f.manager.release_segment(SegmentId(7)).unwrap_err();
    assert_eq!(err, GpuManagerError::UnknownSegment(7));
}
