use crate::a::gate_residency::GateResidency;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::e::residency_backend::ResidencyBackend;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::a::lock::lock;
use log::warn;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::PoisonError;
use crate::b::residency_error_residency::ResidencyErrorResidency::Backend;
use crate::b::residency_error_residency::ResidencyErrorResidency::UnknownIndex;

impl ResidencyController {
    pub(crate) fn unregister(&self, id: &IndexId) -> Result<usize, ResidencyErrorResidency> {
        let entry = self.require(id)?;
        let released = {
            let mut gate = lock(&entry.gate);
            if gate.closed {
                return Err(UnknownIndex(id.clone()));
            }
            let released = match entry.backend() {
                Some(backend) => {
                    backend
                        .shutdown()
                        .map_err(|msg| {
                            warn!("shutdown of index {} failed: {msg}", id.as_str());
                            Backend(msg)
                        })?
                }
                None => 0,
            };
            gate.closed = true;
            entry.set_backend(None);
            released
        };
        let mut registry = self.registry.write().unwrap_or_else(PoisonError::into_inner);
        if registry.get(id).is_some_and(|e| Arc::ptr_eq(e, &entry)) {
            registry.remove(id);
        }
        Ok(released)
    }
}
