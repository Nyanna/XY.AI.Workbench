use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use std::option::Option;

impl ResidencyDirectory {
    pub(crate) fn get(&self, id: EntryId) -> Option<ResidentReconcile> {
        self.lock().get(&id).copied()
    }
}
