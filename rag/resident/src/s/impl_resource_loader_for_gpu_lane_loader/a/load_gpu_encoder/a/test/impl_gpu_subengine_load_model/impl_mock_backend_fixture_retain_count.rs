use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::mock_backend_fixture::MockBackendFixture;
use crate::a::lock::lock;
use std::iter::Iterator;

impl MockBackendFixture {
    pub(crate) fn retain_count(&self, ordinal: u32) -> usize {
        lock(&self.retained).iter().filter(|o| **o == ordinal).count()
    }
}
