use crate::a::access_kind::AccessKind;
use crate::a::batch_rows_index::BATCH_ROWSIndex;
use crate::a::backing::Backing;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::entry_id::EntryId;
use crate::b::entry_index::EntryIndex;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use crate::a::open_options_open::OpenOptionsOpen;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::OnceLock;
use std::vec::Vec;
use tracing::info;

impl LazyIndexFile {
    pub(crate) fn open(&self) -> Result<LoadedIndex, OpenError> {
        let (backing, access) = self.load_backing()?;
        let bytes = backing.bytes();
        let info = self.decoder.read_info(bytes).map_err(|c| self.fail(c))?;
        let pairs = self
            .decoder
            .read_ids_stamps(bytes, &info)
            .map_err(|c| self.fail(c))?;
        if pairs.len() as u64 != info.rows {
            return Err(
                self
                    .fail(
                        format!(
                            "row count mismatch: header {} vs. {} ids", info.rows, pairs
                            .len()
                        ),
                    ),
            );
        }
        let highest = pairs.iter().map(|&(_, s)| s).max();
        let mut entries: Vec<EntryIndex> = pairs
            .iter()
            .enumerate()
            .map(|(row, &(id, stamp))| EntryIndex {
                id: EntryId(id),
                stamp: Stamp(stamp),
                row: row as u64,
            })
            .collect();
        entries.sort_by_key(|e| e.id);
        if let Some(w) = entries.windows(2).find(|w| w[0].id == w[1].id) {
            return Err(self.fail(format!("duplicate id {}", w[0].id.0)));
        }
        let counter = Arc::new(StampCounter::resume(info.stored_max_stamp, highest));
        if self.options.verify {
            self.decoder.verify(bytes, &info).map_err(|c| self.fail(c))?;
        }
        let batch_count = (info.rows as usize).div_ceil(BATCH_ROWSIndex);
        let batches = (0..batch_count).map(|_| OnceLock::new()).collect();
        info!(
            path = % self.path.display(), schema_version = info.schema_version, model_id
            = % info.model_id, model_revision = % info.model_revision, access = ? access,
            row_groups = info.row_groups, checksum = if self.options.verify { "ok" } else
            { "übersprungen" }, "index opened"
        );
        Ok(LoadedIndex {
            info,
            access,
            backing,
            entries,
            counter,
            batches,
        })
    }
}
