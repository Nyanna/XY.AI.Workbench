use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::k::mapping_source::MappingSource;
use crate::r::impl_residency_backend_for_index_operations::a::released_segment::ReleasedSegment;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_id::SegmentId;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;

#[test]
fn deferred_regions_are_reclaimed_without_the_structure_lock() {
    let f = FixtureFixture::new();
    f.resident(3);
    let source = f.manager.mapping_source();
    f.manager.release_segment(SegmentId(0)).unwrap();
    assert!(source.reclaim_deferred() >= 1);
    assert_eq!(f.services.arena().stats().live_segments, 0);
    assert_eq!(source.reclaim_deferred(), 0);
}
