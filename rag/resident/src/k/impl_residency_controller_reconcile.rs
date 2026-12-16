use crate::a::gate_residency::GateResidency;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::a::reconcile_summary::ReconcileSummary;
use crate::e::residency_backend::ResidencyBackend;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::a::lock::lock;
use crate::b::residency_error_residency::ResidencyErrorResidency::Backend;
use crate::b::residency_error_residency::ResidencyErrorResidency::UnknownIndex;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl ResidencyController {
    pub(crate) fn reconcile(&self, id: &IndexId) -> Result<ReconcileSummary, ResidencyErrorResidency> {
        let entry = self.require(id)?;
        let gate = lock(&entry.gate);
        if gate.closed {
            return Err(UnknownIndex(id.clone()));
        }
        let Some(backend) = entry.backend() else {
            return Ok(ReconcileSummary::default());
        };
        backend
            .reconcile()
            .map(Option::unwrap_or_default)
            .map_err(Backend)
    }
}
