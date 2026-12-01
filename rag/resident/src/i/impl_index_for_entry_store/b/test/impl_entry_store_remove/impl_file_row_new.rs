#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::file_row::FileRow;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::f16_vector::f16_vector;
use std::option::Option::None;

impl FileRow {
    pub(crate) fn new(id: u64, stamp: u64) -> Self {
        FileRow {
            id,
            stamp,
            vector: f16_vector(id as f32),
            source: (format!("a/{id}.txt"), id * 10, id * 10 + 5),
            checksum: None,
        }
    }
}
