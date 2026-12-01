use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::stamp::Stamp;
use std::option::Option;

impl ResidencyDirectory {
    pub(crate) fn stamp(&self, id: EntryId) -> Option<Stamp> {
        self.lock().get(&id).map(|r| r.stamp)
    }
}
