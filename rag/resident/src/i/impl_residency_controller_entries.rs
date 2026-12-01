use crate::g::index_entry::IndexEntry;
use crate::a::index_id::IndexId;
use crate::h::residency_controller::ResidencyController;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::PoisonError;
use std::vec::Vec;

impl ResidencyController {
    pub(crate) fn entries(&self) -> Vec<Arc<IndexEntry>> {
        self.registry
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .cloned()
            .collect()
    }
}
