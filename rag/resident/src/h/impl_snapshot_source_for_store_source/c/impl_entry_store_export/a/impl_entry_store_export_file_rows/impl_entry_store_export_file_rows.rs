use crate::b::checksum_provider::ChecksumProvider;
use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::h::impl_snapshot_source_for_store_source::a::export_error::ExportError;
use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::a::shared_bytes::SharedBytes;
use crate::c::slot_entry::SlotEntry;
use crate::a::stamp::Stamp;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

impl EntryStore {
    pub(crate) fn export_file_rows(
        &self,
        file: &LazyIndexFile,
        overlay: &BTreeMap<EntryId, SlotEntry>,
        out: &mut Vec<ExportedEntry>,
    ) -> Result<(), ExportError> {
        let rows: Vec<(EntryId, Stamp)> = file
            .stamps()
            .map_err(|e| ExportError(e.to_string()))?
            .into_iter()
            .filter(|(id, _)| !overlay.contains_key(id))
            .collect();
        if rows.is_empty() {
            return Ok(());
        }
        let stored: HashMap<EntryId, u64> = self
            .checksum
            .stored_checksums(file.path())
            .map_err(ExportError)?
            .into_iter()
            .collect();
        let expected_len = self.header.vector_bytes();
        out.reserve(rows.len());
        for (id, stamp) in rows {
            let vector = file.read_vector(id);
            if vector.is_empty() || vector.len() != expected_len {
                return Err(
                    ExportError(
                        format!(
                            "entry {}: decode failure, vector has {} bytes, expected {}",
                            id.0, vector.len(), expected_len
                        ),
                    ),
                );
            }
            let Some(meta) = file.read_meta(id) else {
                return Err(
                    ExportError(format!("entry {}: decode failure, no payload", id.0)),
                );
            };
            let Some(&checksum) = stored.get(&id) else {
                return Err(ExportError(format!("entry {}: no stored checksum", id.0)));
            };
            out.push(ExportedEntry {
                id,
                stamp,
                vector,
                meta,
                checksum,
            });
        }
        Ok(())
    }
}
