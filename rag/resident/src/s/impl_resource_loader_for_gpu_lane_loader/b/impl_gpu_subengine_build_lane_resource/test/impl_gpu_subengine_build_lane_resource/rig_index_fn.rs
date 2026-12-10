use crate::g::allocator_set::AllocatorSet;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::f::gpu_error::GpuError;
use crate::h::index_shared::IndexShared;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::h::reserved_vram::ReservedVram;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::rig_index::RigIndex;
use crate::j::vram_manager::VramManager;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn rigIndex() -> RigIndex {
    let backend = MockBackendFixture::single();
    let vram = VramManager::new(0, Arc::clone(&backend) as Arc<dyn GpuBackendBackend>, &configFixture());
    let reserved = vram.reserved().unwrap();
    let shared = IndexShared::new(
            Arc::clone(reserved.allocators()),
            backend.table_sink(0),
            backend.root_slot(0),
        )
        .unwrap();
    RigIndex {
        backend,
        shared: Arc::new(shared),
        _vram: vram,
    }
}
