use crate::b::residency_error_residency::ResidencyErrorResidency::UnknownIndex;
use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use std::clone::Clone;
use std::result::Result;
use std::sync::Arc;

impl ResidencyController {
    pub(crate) fn require(&self, id: &IndexId) -> Result<Arc<IndexEntry>, ResidencyErrorResidency> {
        self.find(id).ok_or_else(|| UnknownIndex(id.clone()))
    }
}
