use crate::g::index_store::IndexStore;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::save_outcome::SaveOutcome;
use std::result::Result;
use crate::a::index_id::IndexId;
use crate::a::resident_error::ResidentError::Index;
impl ResidentCore {
    /// Persists the registered index through its ordinary Index contract.
    pub(crate) fn save(&self, index: &str) -> Result<(), ResidentError> {
        self.engine
            .index(&IndexId(index.to_owned()))
            .ok_or_else(|| Index(format!("index {index:?} is not open")))?
            .save()
            .map(|_| ())
            .map_err(|error| Index(format!("{error:?}")))
    }
}
