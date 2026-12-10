#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::checksum_of::checksum_of;

impl Row {
    pub(crate) fn stored_checksum(&self) -> u64 {
        self.checksum
            .unwrap_or_else(|| checksum_of(
                &self.vector_bytes(),
                &self.file,
                self.start,
                self.end,
            ))
    }
}
