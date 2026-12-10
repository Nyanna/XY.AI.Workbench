#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::fake_services::FakeServices;
use crate::m::gpu_manager::GpuManager;
use crate::b::gpu_manager_config::GpuManagerConfig;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::k::gpu_services::GpuServices;
use crate::e::lazy_index::LazyIndex;
use crate::h::loaded_queue::LoadedQueue;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::default::Default;
use std::option::Option::None;
use std::result::Result;
use std::sync::Arc;

pub(crate) fn build_with(
    cfg: GpuManagerConfig,
    index: Arc<dyn LazyIndex>,
) -> Result<GpuManager, GpuManagerError> {
    GpuManager::new(
        FakeServices::new(1 << 20) as Arc<dyn GpuServices>,
        index,
        Arc::new(ScopeResolverRegistry::with_defaults()),
        None,
        LoadedQueue::default(),
        cfg,
    )
}
