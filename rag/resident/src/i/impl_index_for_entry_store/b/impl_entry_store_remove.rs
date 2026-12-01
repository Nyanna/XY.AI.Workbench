use crate::b::entry_error::EntryError;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::b::live::Live;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use crate::c::slot_entry::SlotEntry;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
use crate::b::stamp_signal::StampSignal;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use tracing::info;

impl EntryStore {
    pub(crate) fn remove(&self, id: EntryId) -> Result<Option<Stamp>, EntryError> {
        let rt = self.runtime()?;
        let mut overlay = self.overlay_write();
        let in_file = match &self.file {
            Some(file) => file.stamp(id)?.is_some(),
            None => false,
        };
        let exists = match overlay.get(&id) {
            Some(SlotEntry::Live(_)) => true,
            Some(SlotEntry::Tombstone) => false,
            None => in_file,
        };
        if !exists {
            return Ok(None);
        }
        let stamp = rt.counter.next()?;
        if in_file {
            overlay.insert(id, SlotEntry::Tombstone);
        } else {
            overlay.remove(&id);
        }
        self.change_seq.fetch_add(1, Ordering::SeqCst);
        rt.signal.publish(stamp);
        info!(entry = id.0, stamp = stamp.0, "entry removed");
        Ok(Some(stamp))
    }
}

#[cfg(test)]
#[path = "test/impl_entry_store_remove.rs"]
mod tests;
