use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::a::lock::lock;
use std::clone::Clone;
use std::sync::Arc;

impl MockFactory {
    pub(crate) fn backend(&self, id: &IndexId) -> Arc<MockBackendResidency> {
        Arc::clone(lock(&self.backends).entry(id.clone()).or_default())
    }
}
