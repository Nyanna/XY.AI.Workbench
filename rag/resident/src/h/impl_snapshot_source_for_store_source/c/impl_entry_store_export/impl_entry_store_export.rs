use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::b::exported::Exported;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::b::live::Live;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use crate::a::shared_bytes::SharedBytes;
use crate::c::slot_entry::SlotEntry;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

impl EntryStore {
    pub(crate) fn export(&self) -> Result<Option<Exported>, ExportError> {
        if !self.is_dirty() {
            return Ok(None);
        }
        let rt = self.runtime().map_err(|e| ExportError(e.to_string()))?;
        let (seq, max_stamp, overlay) = {
            let guard = self.overlay_read();
            let seq = self.change_seq.load(SeqCst);
            if seq <= self.saved_seq.load(SeqCst) {
                return Ok(None);
            }
            (seq, rt.counter.max_raw().unwrap_or(0), guard.clone())
        };
        let mut entries = Vec::new();
        if let Some(file) = &self.file {
            self.export_file_rows(file, &overlay, &mut entries)?;
        }
        for (id, slot) in overlay {
            if let SlotEntry::Live(live) = slot {
                entries
                    .push(ExportedEntry {
                        id,
                        stamp: live.stamp,
                        vector: live.vector,
                        meta: live.meta,
                        checksum: live.checksum,
                    });
            }
        }
        entries.sort_by_key(|e| e.id);
        Ok(
            Some(Exported {
                seq,
                max_stamp,
                entries,
            }),
        )
    }
}
