#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::n::impl_gpu_manager_stats::a::gpu_index_stats::GpuIndexStats;
use crate::m::gpu_manager::GpuManager;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::segment_bytes_fixture::SEGMENT_BYTESFixture;

#[test]
fn stats_follow_the_published_segments() {
    let f = FixtureFixture::new();
    f.resident(3);
    let stats = f.manager.stats();
    assert_eq!(stats.segments, 1);
    assert_eq!(stats.pending_updates, 0);
    assert!(stats.resident_bytes >= SEGMENT_BYTESFixture);
    assert_eq!(stats.resident_bytes, f.manager.resident_bytes());
    assert_eq!(f.manager.segment_count(), 1);
    assert_eq!(f.manager.pending_updates(), 0);
}
