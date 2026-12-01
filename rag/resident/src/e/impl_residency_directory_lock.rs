use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use std::collections::BTreeMap;
use std::sync::MutexGuard;

impl ResidencyDirectory {
    pub(crate) fn lock(&self) -> MutexGuard<'_, BTreeMap<EntryId, ResidentReconcile>> {
        self.map.lock().unwrap_or_else(|e| e.into_inner())
    }
}
