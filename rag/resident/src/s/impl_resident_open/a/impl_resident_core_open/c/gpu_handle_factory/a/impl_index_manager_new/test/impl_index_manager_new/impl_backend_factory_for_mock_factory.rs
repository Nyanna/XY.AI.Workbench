use crate::g::backend_factory::BackendFactory;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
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
