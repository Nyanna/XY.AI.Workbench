use crate::g::impl_index_saver_save::a::save_outcome::SaveOutcome;
use crate::t::index_store::IndexStore;
use crate::t::resident_error::ResidentError;
use std::result::Result;
use std::string::ToString;

impl IndexStore {
    /// Blocking; `SaveOutcome::Unchanged` when nothing changed since the last save.
    pub(crate) fn save(&self) -> Result<SaveOutcome, ResidentError> {
        self.saver.save().map_err(|e| ResidentError::Index(e.to_string()))
    }
}
