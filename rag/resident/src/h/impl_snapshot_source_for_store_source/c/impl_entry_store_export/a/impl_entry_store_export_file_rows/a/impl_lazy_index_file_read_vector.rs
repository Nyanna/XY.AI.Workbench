use crate::b::decoded_batch::DecodedBatch;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::row_lookup::RowLookup;
use crate::a::shared_bytes::SharedBytes;
use std::default::Default;

impl LazyIndexFile {
    pub(crate) fn read_vector(&self, id: EntryId) -> SharedBytes {
        match self.lookup(id) {
            RowLookup::Found(batch, i) => {
                batch.vectors.get(i).cloned().unwrap_or_default()
            }
            _ => SharedBytes::default(),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_lazy_index_file_read_vector.rs"]
mod tests;
