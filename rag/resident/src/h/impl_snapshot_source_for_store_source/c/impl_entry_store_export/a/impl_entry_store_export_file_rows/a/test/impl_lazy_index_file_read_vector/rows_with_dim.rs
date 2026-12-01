#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn rows_with_dim(n: u64, dim: usize) -> Vec<Row> {
    (1..=n).map(|i| Row::with_dim(i * 10, i, dim)).collect()
}
