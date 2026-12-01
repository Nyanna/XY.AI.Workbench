use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_backend_residency::MockBackendResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_factory::MockFactory;
use crate::a::lock::lock;
use std::clone::Clone;
use std::sync::Arc;

impl MockFactory {
    pub(crate) fn backend(&self, id: &IndexId) -> Arc<MockBackendResidency> {
        Arc::clone(lock(&self.backends).entry(id.clone()).or_default())
    }
}
