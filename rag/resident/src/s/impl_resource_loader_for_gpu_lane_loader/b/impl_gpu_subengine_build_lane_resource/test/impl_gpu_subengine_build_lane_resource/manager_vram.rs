use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::config_fixture::configFixture;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn managerVram(backend: &Arc<MockBackendFixture>) -> Arc<VramManager> {
    VramManager::new(0, Arc::clone(backend) as Arc<dyn GpuBackendBackend>, &configFixture())
}
