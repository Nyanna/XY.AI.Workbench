use crate::a::d_type::DType;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fake_services::FakeServices;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixed_index::FixedIndex;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::fixture_fixture::FixtureFixture;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::d::index::Index;
use crate::h::loaded_queue::LoadedQueue;
use crate::d::reference_index::ReferenceIndex;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::config_fixture_test::configFixtureTest;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;

impl FixtureFixture {
    pub(crate) fn with_capacity(capacity: u64) -> FixtureFixture {
        let services = FakeServices::new(capacity);
        let index = ReferenceIndex::new_shared(DType::F32);
        let queue = LoadedQueue::default();
        let manager = GpuManager::new(
            Arc::clone(&services) as Arc<dyn GpuServices>,
            Arc::new(FixedIndex(Arc::clone(&index) as Arc<dyn Index>)),
            Arc::new(ScopeResolverRegistry::with_defaults()),
            None,
            queue.clone(),
            configFixtureTest(),
            )
            .unwrap();
        FixtureFixture {
            services,
            index,
            queue,
            manager,
        }
    }
}
