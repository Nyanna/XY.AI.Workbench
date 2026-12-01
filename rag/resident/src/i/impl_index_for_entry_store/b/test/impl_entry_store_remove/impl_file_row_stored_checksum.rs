#[cfg(test)]
use crate::i::impl_index_for_entry_store::b::impl_entry_store_remove::tests::file_row::FileRow;
use crate::b::compute_checksum_parts::compute_checksum_parts::compute_checksum_parts;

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
