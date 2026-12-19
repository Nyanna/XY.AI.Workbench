use crate::f::index_saver::IndexSaver;
use crate::g::index_store::IndexStore;
use crate::a::resident_error::ResidentError;
use crate::h::impl_index_store_save::a::save_error::SaveError;
use crate::a::save_outcome::SaveOutcome;
use crate::a::resident_error::ResidentError::Index;
use std::result::Result;
use std::string::ToString;
use std::time::{Duration, Instant};
use crate::g::index_store::IndexPersistence;
use log::warn;
impl IndexStore {
    /// Blocking; returns `Unchanged` when there is nothing to persist.
    pub(crate) fn save(&self) -> Result<SaveOutcome, ResidentError> {
        let mut state = self.persistence.lock();
        self.save_locked(&mut state)
    }
    fn save_locked(
        &self,
        state: &mut IndexPersistence,
    ) -> Result<SaveOutcome, ResidentError> {
        let result = self.saver.save().map_err(|error| Index(error.to_string()))?;
        state.last_save = Some(Instant::now());
        Ok(result)
    }
    pub(crate) fn save_after_change(&self) {
        let Some(mut state) = self.persistence.try_lock() else { return };
        if !state.lazy
            || state
                .last_save
                .is_some_and(|last| last.elapsed() <= Duration::from_secs(180))
        {
            return;
        }
        if let Err(error) = self.save_locked(&mut state) {
            warn!("saving index {} after a change: {error}", self.id.0);
        }
    }
}
