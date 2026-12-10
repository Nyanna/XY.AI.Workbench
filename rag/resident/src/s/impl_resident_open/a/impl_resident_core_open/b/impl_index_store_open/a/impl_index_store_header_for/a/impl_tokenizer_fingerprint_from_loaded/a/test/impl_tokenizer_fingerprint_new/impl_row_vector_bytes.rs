#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use std::iter::Iterator;
use std::vec::Vec;

impl Row {
    pub(crate) fn vector_bytes(&self) -> Vec<u8> {
        self.vector.iter().flat_map(|b| b.to_le_bytes()).collect()
    }
}
