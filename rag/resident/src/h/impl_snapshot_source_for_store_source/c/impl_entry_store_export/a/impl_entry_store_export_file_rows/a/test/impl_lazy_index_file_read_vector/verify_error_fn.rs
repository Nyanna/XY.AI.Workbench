use crate::c::decode_error::DecodeError;
use crate::a::file_info::FileInfo;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::info_for::info_for;

pub(crate) fn verify_error(bytes: &[u8], rows: u64) -> DecodeError {
    decoder().verify_inner(bytes, &info_for(rows)).unwrap_err()
}
