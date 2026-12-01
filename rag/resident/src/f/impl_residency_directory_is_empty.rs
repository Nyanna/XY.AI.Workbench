use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;

impl ResidencyDirectory {
    pub(crate) fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }
}
