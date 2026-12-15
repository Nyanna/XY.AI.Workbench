use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::a::lock::lock;
use std::clone::Clone;
use std::sync::Arc;

impl MockFactory {
    pub(crate) fn backend(&self, id: &IndexId) -> Arc<MockBackendResidency> {
        Arc::clone(lock(&self.backends).entry(id.clone()).or_default())
    }
}
