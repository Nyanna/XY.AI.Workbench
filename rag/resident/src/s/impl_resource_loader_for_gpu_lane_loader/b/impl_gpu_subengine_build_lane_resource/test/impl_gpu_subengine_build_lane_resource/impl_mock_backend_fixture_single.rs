#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use std::sync::Arc;

impl MockBackendFixture {
    pub(crate) fn single() -> Arc<MockBackendFixture> {
        MockBackendFixture::new(&[0])
    }
}
