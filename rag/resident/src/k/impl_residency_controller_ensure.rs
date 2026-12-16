use crate::b::residency_error_residency::ResidencyErrorResidency::Backend;
use crate::b::residency_error_residency::ResidencyErrorResidency::UnknownIndex;
use crate::g::backend_factory::BackendFactory;
use crate::a::ensure_summary::EnsureSummary;
use crate::a::gate_residency::GateResidency;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::index_spec::IndexSpec;
use crate::e::residency_backend::ResidencyBackend;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::a::lock::lock;
use log::warn;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result;
use std::sync::Arc;

impl ResidencyController {
    pub(crate) fn ensure(
        &self,
        id: &IndexId,
        scope: &Scope,
    ) -> Result<EnsureSummary, ResidencyErrorResidency> {
        let entry = self.require(id)?;
        let gate = lock(&entry.gate);
        if gate.closed {
            return Err(UnknownIndex(id.clone()));
        }
        let backend = match entry.backend() {
            Some(backend) => backend,
            None => {
                let backend = self
                    .factory
                    .create(id, &entry.spec, Arc::clone(&entry.index))
                    .map_err(|msg| {
                        warn!(
                            "backend creation for index {} failed: {msg}", id.as_str()
                        );
                        Backend(msg)
                    })?;
                entry.set_backend(Some(Arc::clone(&backend)));
                backend
            }
        };
        backend.ensure(scope).map_err(Backend)
    }
}
