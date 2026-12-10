use crate::f::allocator::Allocator;
use crate::f::ensure_report::EnsureReport;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::set::set;
use std::ops::Index;
use std::sync::atomic::Ordering;

#[test]
fn segment_without_device_address_is_released_again() {
    let f = FixtureFixture::new();
    f.put(1, 2, 1.0);
    f.services.fail_base.store(true, Ordering::SeqCst);
    let report = f.manager.ensure(&set(&[1])).unwrap();
    assert!(matches!(report.failed[0].1, GpuManagerError::Memory(_)));
    assert_eq!(f.services.arena().stats().live_segments, 0);
}
