#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::e::lazy_index::LazyIndex;
use crate::h::loaded_queue::LoadedQueue;
use crate::a::mib_arenas::MIBArenas;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::config_fixture_test::configFixtureTest;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;

/// A manager over fresh services and the given index source.
pub(crate) fn buildFixture(index: Arc<dyn LazyIndex>) -> (Arc<FakeServices>, LoadedQueue, GpuManager) {
    let services = FakeServices::new(MIBArenas);
    let queue = LoadedQueue::default();
    let manager = GpuManager::new(
        Arc::clone(&services) as Arc<dyn GpuServices>,
        index,
        Arc::new(ScopeResolverRegistry::with_defaults()),
        None,
        queue.clone(),
        configFixtureTest(),
        )
        .unwrap();
    (services, queue, manager)
}
