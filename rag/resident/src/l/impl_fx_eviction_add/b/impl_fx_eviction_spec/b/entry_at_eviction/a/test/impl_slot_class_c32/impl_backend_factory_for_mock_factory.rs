use crate::g::backend_factory::BackendFactory;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_backend_residency::MockBackendResidency;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::mock_factory::MockFactory;
use crate::e::residency_backend::ResidencyBackend;
use crate::a::lock::lock;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;

impl BackendFactory for MockFactory {
    fn create(
        &self,
        id: &IndexId,
        spec: &IndexSpec,
        _index: Arc<IndexManager>,
    ) -> Result<Arc<dyn ResidencyBackend>, String> {
        self.create_calls.fetch_add(1, Ordering::SeqCst);
        *lock(&self.last_spec) = Some(*spec);
        let failing = self.fail_remaining.load(Ordering::SeqCst) > 0;
        if failing {
            self.fail_remaining.fetch_sub(1, Ordering::SeqCst);
            return Err("factory failed".to_string());
        }
        let backend: Arc<dyn ResidencyBackend> = self.backend(id);
        Ok(backend)
    }
}
