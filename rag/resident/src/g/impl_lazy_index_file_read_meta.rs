use crate::b::decoded_batch::DecodedBatch;
use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::row_lookup::RowLookup;
use crate::a::shared_bytes::SharedBytes;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::c::row_lookup::RowLookup::Found;

impl LazyIndexFile {
    pub(crate) fn read_meta(&self, id: EntryId) -> Option<SharedBytes> {
        match self.lookup(id) {
            Found(batch, i) => {
                Some(batch.metas.get(i).cloned().unwrap_or_default())
            }
            _ => None,
        }
    }
}
