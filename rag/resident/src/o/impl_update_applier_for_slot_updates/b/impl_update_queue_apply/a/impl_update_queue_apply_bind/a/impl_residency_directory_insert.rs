use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use std::option::Option;

impl ResidencyDirectory {
    /// Inserts or replaces; returns the previous entry.
    pub(crate) fn insert(&self, id: EntryId, slot: SlotRef, known: Stamp) -> Option<ResidentReconcile> {
        let resident = ResidentReconcile { slot, stamp: known };
        self.lock().insert(id, resident)
    }
}
