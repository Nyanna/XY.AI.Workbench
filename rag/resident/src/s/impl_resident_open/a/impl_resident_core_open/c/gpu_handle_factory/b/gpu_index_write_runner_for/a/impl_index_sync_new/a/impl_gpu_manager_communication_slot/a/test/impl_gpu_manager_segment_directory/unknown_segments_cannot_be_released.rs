#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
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
