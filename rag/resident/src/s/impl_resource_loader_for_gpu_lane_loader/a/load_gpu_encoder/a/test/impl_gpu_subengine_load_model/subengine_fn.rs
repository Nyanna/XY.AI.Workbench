use crate::e::gpu_config::GpuConfig;
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::config_fixture::configFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::subengine_with::subengine_with;
use std::sync::Arc;

pub(crate) fn subengine(backend: &Arc<MockBackendFixture>) -> Arc<GpuSubengine> {
    subengine_with(backend, configFixture())
}
