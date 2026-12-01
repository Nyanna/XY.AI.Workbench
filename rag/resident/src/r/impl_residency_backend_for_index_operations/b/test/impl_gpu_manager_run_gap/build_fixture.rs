#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::e::lazy_index::LazyIndex;
use crate::h::loaded_queue::LoadedQueue;
use crate::a::mib_arenas::MIBArenas;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::config_fixture_test::configFixtureTest;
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
