#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::e::lane::Lane;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::a::segment_id::SegmentId;
use crate::a::vram_table::VramTable;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::lane_fixture::laneFixture;

#[test]
fn a_changed_segment_set_is_written() {
    let f = FixtureFixture::new();
    f.resident(3);
    let mut lane = laneFixture();
    let first = f.manager.sync_to_vram(&mut lane).unwrap();
    f.manager.release_segment(SegmentId(0)).unwrap();
    let second = f.manager.sync_to_vram(&mut lane).unwrap();
    assert!(second.version > first.version);
    assert_eq!(second.segment_count, 0);
    assert_eq!(second.segments_addr, 0);
}
