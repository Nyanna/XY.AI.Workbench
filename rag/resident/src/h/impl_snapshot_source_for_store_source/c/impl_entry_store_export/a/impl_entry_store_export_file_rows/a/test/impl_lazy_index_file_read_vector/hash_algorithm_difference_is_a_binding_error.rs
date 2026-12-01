use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::a::key_hash_algorithm::KEY_HASH_ALGORITHM;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::checksum_of::checksum_of;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;
use std::sync::Arc;

#[test]
fn hash_algorithm_difference_is_a_binding_error() {
    let mut expected = headerParquet(0);
    expected.hash_algorithm = HashAlgorithm::Fast128;
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    let bytes = write_fileParquet(2, &rows(2), 4);
    assert!(d.read_info(& bytes).unwrap_err().contains(KEY_HASH_ALGORITHM));
}
