use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::h::residency_controller::ResidencyController;
use std::option::Option;
use std::sync::Arc;
use std::sync::PoisonError;

impl ResidencyController {
    pub(crate) fn find(&self, id: &IndexId) -> Option<Arc<IndexEntry>> {
        self.registry.read().unwrap_or_else(PoisonError::into_inner).get(id).cloned()
    }
}
