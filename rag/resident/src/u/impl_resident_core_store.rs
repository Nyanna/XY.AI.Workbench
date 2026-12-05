use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use crate::u::resident_core::ResidentCore;
use std::iter::Iterator;
use std::result::Result;
use std::sync::Arc;

impl ResidentCore {
    /// The open index `name`.
    pub(crate) fn store(&self, name: &str) -> Result<&Arc<IndexStore>, ResidentError> {
        self.indexes.iter().find(|store| store.id.0 == name).ok_or_else(|| {
            ResidentError::Index(format!(
                "index {name:?} is not open; list it in ResidentConfig::indexes"
            ))
        })
    }
}
