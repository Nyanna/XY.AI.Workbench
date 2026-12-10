#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn rows_with_dim(n: u64, dim: usize) -> Vec<Row> {
    (1..=n).map(|i| Row::with_dim(i * 10, i, dim)).collect()
}
