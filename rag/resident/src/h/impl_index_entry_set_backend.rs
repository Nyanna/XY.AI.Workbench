use crate::g::index_entry::IndexEntry;
use crate::e::residency_backend::ResidencyBackend;
use std::ops::DerefMut;
use std::option::Option;
use std::sync::Arc;
use std::sync::PoisonError;

impl IndexEntry {
    pub(crate) fn set_backend(&self, backend: Option<Arc<dyn ResidencyBackend>>) {
        *self.backend.write().unwrap_or_else(PoisonError::into_inner) = backend;
    }
}
