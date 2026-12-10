#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_row::FileRow;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::f16_vector::f16_vector;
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
