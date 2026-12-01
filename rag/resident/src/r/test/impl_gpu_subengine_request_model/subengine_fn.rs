use crate::e::gpu_config::GpuConfig;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::config_fixture::configFixture;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::subengine_with::subengine_with;
use std::sync::Arc;

pub(crate) fn subengine(backend: &Arc<MockBackendFixture>) -> Arc<GpuSubengine> {
    subengine_with(backend, configFixture())
}
