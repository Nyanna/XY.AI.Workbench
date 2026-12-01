#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::checksum_of::checksum_of;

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
