#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_row::FileRow;
use crate::d::encode_meta_parts::encode_meta_parts;
use std::vec::Vec;

impl FileRow {
    pub(crate) fn meta(&self) -> Vec<u8> {
        crate::d::encode_meta_parts::encode_meta_parts(&self.source.0, self.source.1, self.source.2)
    }
}
