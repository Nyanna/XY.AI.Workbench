use crate::b::decoded_batch::DecodedBatch;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::b::payload_index::PayloadIndex;
use crate::c::row_lookup::RowLookup;
use crate::a::shared_bytes::SharedBytes;
use std::default::Default;
use crate::c::row_lookup::RowLookup::Found;

impl LazyIndexFile {
    pub(crate) fn read(&self, id: EntryId) -> PayloadIndex {
        match self.lookup(id) {
            Found(batch, i) => {
                PayloadIndex {
                    vector: batch.vectors.get(i).cloned().unwrap_or_default(),
                    meta: batch.metas.get(i).cloned().unwrap_or_default(),
                }
            }
            _ => PayloadIndex::default(),
        }
    }
}
