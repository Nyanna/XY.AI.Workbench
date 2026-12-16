use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn managerVram(backend: &Arc<MockBackendFixture>) -> Arc<VramManager> {
    VramManager::new(0, Arc::clone(backend) as Arc<dyn GpuBackendBackend>, &configFixture())
}
