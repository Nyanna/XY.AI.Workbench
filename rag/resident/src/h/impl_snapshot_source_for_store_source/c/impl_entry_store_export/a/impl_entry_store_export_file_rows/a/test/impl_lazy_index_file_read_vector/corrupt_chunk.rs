#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::chunk::chunk;
use std::ops::IndexMut;

pub(crate) fn corrupt_chunk(bytes: &mut [u8], group: usize, root: usize) {
    let range = chunk(bytes, group, root);
    bytes[range].fill(0xAB);
}
