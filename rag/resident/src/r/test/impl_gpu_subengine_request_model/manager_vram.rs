use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::j::vram_manager::VramManager;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::config_fixture::configFixture;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn managerVram(backend: &Arc<MockBackendFixture>) -> Arc<VramManager> {
    VramManager::new(0, Arc::clone(backend) as Arc<dyn GpuBackendBackend>, &configFixture())
}
