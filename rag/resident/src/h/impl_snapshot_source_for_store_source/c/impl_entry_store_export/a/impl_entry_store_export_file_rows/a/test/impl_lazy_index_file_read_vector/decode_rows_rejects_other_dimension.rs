use crate::c::decode_error::DecodeError;
use crate::b::decoded_batch::DecodedBatch;
use crate::a::file_info::FileInfo;
use crate::b::index_header::IndexHeader;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::assert_data::assert_data;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::checksum_of::checksum_of;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::info_for::info_for;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;
use std::sync::Arc;

#[test]
fn decode_rows_rejects_other_dimension() {
    let bytes = write_fileParquet(2, &rows(2), 8);
    let mut expected = headerParquet(0);
    expected.dimension = 8;
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    assert_data(d.decode_rows_inner(&bytes, &info_for(2), 0, 2).map(|_| ()));
}
