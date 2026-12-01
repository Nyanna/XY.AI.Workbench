#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use std::sync::Arc;

impl MockBackendFixture {
    pub(crate) fn single() -> Arc<MockBackendFixture> {
        MockBackendFixture::new(&[0])
    }
}
