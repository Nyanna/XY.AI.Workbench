use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::update_outcome::UpdateOutcome;
use std::marker::Send;

/// Implemented by the manager; always accessed under its mutex.
pub(crate) trait UpdateApplier: Send {
    fn depth(&self) -> usize;
    /// True if a not-yet-applied update exists for this entry.
    fn is_pending(&self, entry: EntryId) -> bool;
    /// Applies all pending updates and thereby changes the mapping. The caller holds the
    /// residency lock.
    fn apply(&mut self, residency: &ResidencyDirectory) -> UpdateOutcome;
}
