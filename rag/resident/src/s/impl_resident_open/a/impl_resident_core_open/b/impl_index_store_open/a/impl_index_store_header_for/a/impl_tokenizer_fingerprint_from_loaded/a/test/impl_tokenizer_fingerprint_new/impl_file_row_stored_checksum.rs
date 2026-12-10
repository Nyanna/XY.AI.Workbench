#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::file_row::FileRow;
use crate::d::compute_checksum_parts::compute_checksum_parts;

impl FileRow {
    pub(crate) fn stored_checksum(&self) -> u64 {
        self.checksum
            .unwrap_or_else(|| {
                compute_checksum_parts(
                    &self.vector,
                    &self.source.0,
                    self.source.1,
                    self.source.2,
                )
            })
    }
}
