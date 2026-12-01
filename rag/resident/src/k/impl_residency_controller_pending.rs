use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::e::residency_backend::ResidencyBackend;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use std::result::Result::Ok;
use std::result::Result;

impl ResidencyController {
    pub(crate) fn pending(&self, id: &IndexId) -> Result<bool, ResidencyErrorResidency> {
        let entry = self.require(id)?;
        Ok(entry.backend().is_some_and(|b| b.pending()))
    }
}
