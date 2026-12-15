use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::b::live::Live;
use crate::a::shared_bytes::SharedBytes;
use crate::c::slot_entry::SlotEntry;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::slot_entry::SlotEntry::Tombstone;

impl EntryStore {
    pub(crate) fn meta(&self, id: EntryId) -> Option<SharedBytes> {
        match self.overlay_lookup(id) {
            Some(SlotEntry::Live(live)) => Some(live.meta),
            Some(Tombstone) => None,
            None => self.file.as_ref().and_then(|file| file.read_meta(id)),
        }
    }
}
