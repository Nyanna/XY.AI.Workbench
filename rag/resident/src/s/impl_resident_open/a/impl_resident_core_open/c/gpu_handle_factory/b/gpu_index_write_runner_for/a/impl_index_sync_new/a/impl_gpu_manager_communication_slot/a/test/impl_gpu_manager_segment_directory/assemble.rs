use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::f::index_manager::IndexManager;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::managed_index::ManagedIndex;
use crate::d::reference_index::ReferenceIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::rig_index_ops::RigIndexOps;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::config_fixture_test::configFixtureTest;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;

pub(crate) fn assemble(manager: Arc<IndexManager>, capacity: u64) -> RigIndexOps {
    let services = FakeServices::new(capacity);
    let index = ReferenceIndex::new_shared(DType::F32);
    let queue = LoadedQueue::default();
    let gpu = Arc::new(
        GpuManager::new(
            Arc::clone(&services) as Arc<dyn GpuServices>,
            Arc::new(ManagedIndex::new(Arc::clone(&manager))),
            Arc::new(ScopeResolverRegistry::with_defaults()),
            None,
            queue.clone(),
            configFixtureTest(),
            )
            .unwrap(),
    );
    let ops = IndexOperations::new(
        Arc::clone(&manager),
        Arc::clone(&gpu),
        queue.clone(),
    );
    RigIndexOps {
        manager,
        index,
        services,
        gpu,
        queue,
        ops,
    }
}
