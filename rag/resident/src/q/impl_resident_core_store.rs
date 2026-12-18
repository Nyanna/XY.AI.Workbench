use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::Index;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::result::Result;
use std::sync::Arc;
impl ResidentCore {
    /// The open index `name`.
    pub(crate) fn store(&self, name: &str) -> Result<&Arc<IndexStore>, ResidentError> {
        self.indexes
            .iter()
            .find(|store| store.id.0 == name)
            .ok_or_else(|| {
                Index(
                    format!(
                        "index {name:?} is not open; list it in ResidentConfig::indexes"
                    ),
                )
            })
    }
}
