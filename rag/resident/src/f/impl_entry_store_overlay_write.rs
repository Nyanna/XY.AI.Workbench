use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::c::slot_entry::SlotEntry;
use std::collections::BTreeMap;
use std::sync::RwLockWriteGuard;

impl EntryStore {
    pub(crate) fn overlay_write(&self) -> RwLockWriteGuard<'_, BTreeMap<EntryId, SlotEntry>> {
        self.overlay.write().unwrap_or_else(|e| e.into_inner())
    }
}
