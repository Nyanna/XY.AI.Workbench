use crate::b::decoded_batch::DecodedBatch;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::row_lookup::RowLookup;
use crate::a::shared_bytes::SharedBytes;
use std::default::Default;
use crate::c::row_lookup::RowLookup::Found;

impl LazyIndexFile {
    pub(crate) fn read_vector(&self, id: EntryId) -> SharedBytes {
        match self.lookup(id) {
            Found(batch, i) => {
                batch.vectors.get(i).cloned().unwrap_or_default()
            }
            _ => SharedBytes::default(),
        }
    }
}
