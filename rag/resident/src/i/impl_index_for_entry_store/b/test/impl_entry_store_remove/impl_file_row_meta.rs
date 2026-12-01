#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::file_row::FileRow;
use crate::c::encode_meta_parts::encode_meta_parts;
use std::vec::Vec;

impl FileRow {
    pub(crate) fn meta(&self) -> Vec<u8> {
        crate::c::encode_meta_parts::encode_meta_parts(&self.source.0, self.source.1, self.source.2)
    }
}
