use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::b::live::Live;
use crate::a::shared_bytes::SharedBytes;
use crate::c::slot_entry::SlotEntry;
use crate::c::slot_entry::SlotEntry::Live as SlotEntryLive;
use crate::c::slot_entry::SlotEntry::Tombstone;
use std::clone::Clone;
use std::collections::BTreeMap;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;

impl EntryStore {
    pub(crate) fn kept_meta(&self, overlay: &BTreeMap<EntryId, SlotEntry>, id: EntryId) -> SharedBytes {
        match overlay.get(&id) {
            Some(SlotEntryLive(live)) => live.meta.clone(),
            Some(Tombstone) => SharedBytes::default(),
            None => {
                self.file
                    .as_ref()
                    .and_then(|file| file.read_meta(id))
                    .unwrap_or_default()
            }
        }
    }
}
