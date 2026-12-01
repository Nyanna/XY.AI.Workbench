use crate::g::index_entry::IndexEntry;
use crate::e::residency_backend::ResidencyBackend;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;
use std::sync::PoisonError;

impl IndexEntry {
    pub(crate) fn backend(&self) -> Option<Arc<dyn ResidencyBackend>> {
        self.backend.read().unwrap_or_else(PoisonError::into_inner).clone()
    }
}
