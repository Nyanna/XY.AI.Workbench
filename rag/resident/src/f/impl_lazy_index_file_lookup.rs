use crate::c::row_lookup::RowLookup::Failed;
use crate::c::row_lookup::RowLookup::Found;
use crate::c::row_lookup::RowLookup::Unavailable;
use crate::c::row_lookup::RowLookup::Unknown;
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
use crate::c::row_lookup::RowLookup;
use std::cmp::Ord;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use tracing::error;

impl LazyIndexFile {
    pub(crate) fn lookup(&self, id: EntryId) -> RowLookup<'_> {
        let loaded = match self.loaded() {
            Ok(loaded) => loaded,
            Err(err) => {
                error!(
                    path = % self.path.display(), cause = % err,
                    "read on unavailable index"
                );
                return Unavailable;
            }
        };
        let Some(pos) = Self::find(loaded, id) else {
            return Unknown;
        };
        let row = loaded.entries[pos].row;
        let batch_no = (row / BATCH_ROWSIndex as u64) as usize;
        let start = batch_no as u64 * BATCH_ROWSIndex as u64;
        let end = (start + BATCH_ROWSIndex as u64).min(loaded.info.rows);
        let result = loaded
            .batches[batch_no]
            .get_or_init(|| {
                self.decoder
                    .decode_rows(loaded.backing.bytes(), &loaded.info, start, end)
            });
        match result {
            Ok(batch) => Found(batch, (row - start) as usize),
            Err(cause) => {
                error!(
                    path = % self.path.display(), batch = batch_no, cause = % cause,
                    "batch decoding failed"
                );
                Failed
            }
        }
    }
}
