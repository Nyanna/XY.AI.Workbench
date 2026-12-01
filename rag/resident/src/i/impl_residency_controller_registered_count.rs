use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::h::residency_controller::ResidencyController;
use std::sync::PoisonError;

impl ResidencyController {
    pub(crate) fn registered_count(&self) -> usize {
        self.registry.read().unwrap_or_else(PoisonError::into_inner).len()
    }
}
