use crate::f::allocator::Allocator;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::h::loaded_queue::LoadedQueue;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::missing_index::MissingIndex;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::g::segment_arena::SegmentArena;
use crate::j::impl_segment_arena_stats::a::segment_stats::SegmentStats;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::config_fixture_test::configFixtureTest;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn construction_neither_loads_nor_allocates() {
    let services = FakeServices::new(1 << 20);
    let manager = GpuManager::new(
        Arc::clone(&services) as Arc<dyn GpuServices>,
        Arc::new(MissingIndex),
        Arc::new(ScopeResolverRegistry::with_defaults()),
        None,
        LoadedQueue::default(),
        configFixtureTest(),
        )
        .unwrap();
    assert_eq!(services.arena().stats().live_segments, 0);
    assert_eq!(manager.segment_count(), 0);
}
