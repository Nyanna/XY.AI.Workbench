#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
use std::iter::Iterator;
use std::vec::Vec;

impl Row {
    pub(crate) fn vector_bytes(&self) -> Vec<u8> {
        self.vector.iter().flat_map(|b| b.to_le_bytes()).collect()
    }
}
