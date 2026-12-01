#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::lock::lock;
use std::iter::Iterator;

impl MockBackendFixture {
    pub(crate) fn retain_count(&self, ordinal: u32) -> usize {
        lock(&self.retained).iter().filter(|o| **o == ordinal).count()
    }
}
