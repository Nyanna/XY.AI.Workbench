use crate::g::index_store::IndexStore;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::save_outcome::SaveOutcome;
use std::result::Result;

impl ResidentCore {
    /// Writes index `index` to its file; blocking.
    pub(crate) fn save(&self, index: &str) -> Result<(), ResidentError> {
        self.store(index)?.save().map(|_| ())
    }
}
