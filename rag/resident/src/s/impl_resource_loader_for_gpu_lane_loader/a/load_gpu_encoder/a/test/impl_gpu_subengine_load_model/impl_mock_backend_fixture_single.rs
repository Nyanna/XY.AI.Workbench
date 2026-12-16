use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use std::sync::Arc;

impl MockBackendFixture {
    pub(crate) fn single() -> Arc<MockBackendFixture> {
        MockBackendFixture::new(&[0])
    }
}
