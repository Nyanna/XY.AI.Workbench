use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::c::slot_entry::SlotEntry;
use std::collections::BTreeMap;
use std::sync::RwLockReadGuard;

impl EntryStore {
    pub(crate) fn overlay_read(&self) -> RwLockReadGuard<'_, BTreeMap<EntryId, SlotEntry>> {
        self.overlay.read().unwrap_or_else(|e| e.into_inner())
    }
}
