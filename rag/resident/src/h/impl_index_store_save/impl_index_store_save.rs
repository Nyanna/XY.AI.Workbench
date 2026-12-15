use crate::f::index_saver::IndexSaver;
use crate::g::index_store::IndexStore;
use crate::a::resident_error::ResidentError;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use std::result::Result;
use std::string::ToString;
use crate::a::resident_error::ResidentError::Index;

impl IndexStore {
    /// Blocking; `SaveOutcome::Unchanged` when nothing changed since the last save.
    pub(crate) fn save(&self) -> Result<SaveOutcome, ResidentError> {
        self.saver.save().map_err(|e| Index(e.to_string()))
    }
}
