use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::c::slot_entry::SlotEntry;
use std::option::Option;

impl EntryStore {
    pub(crate) fn overlay_lookup(&self, id: EntryId) -> Option<SlotEntry> {
        self.overlay_read().get(&id).cloned()
    }
}
