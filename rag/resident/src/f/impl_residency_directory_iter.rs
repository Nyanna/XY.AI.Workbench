use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use std::iter::Iterator;
use std::vec::Vec;

impl ResidencyDirectory {
    /// Snapshot, ascending by entry id.
    pub(crate) fn iter(&self) -> Vec<(EntryId, ResidentReconcile)> {
        self.lock().iter().map(|(id, r)| (*id, *r)).collect()
    }
}
