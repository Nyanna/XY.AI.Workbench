use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::stamp::Stamp;
use std::option::Option::None;
use std::option::Option::Some;

impl ResidencyDirectory {
    /// Records the return stamp of an own write as known; the slot stays unchanged.
    /// Returns `false` (no change) if `id` is not resident.
    pub(crate) fn set_known_stamp(&self, id: EntryId, known: Stamp) -> bool {
        match self.lock().get_mut(&id) {
            Some(resident) => {
                resident.stamp = known;
                true
            }
            None => false,
        }
    }
}
