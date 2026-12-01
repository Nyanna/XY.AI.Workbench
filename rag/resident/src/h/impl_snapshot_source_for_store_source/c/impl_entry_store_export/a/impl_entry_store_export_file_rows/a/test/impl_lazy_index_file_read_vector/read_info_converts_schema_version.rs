#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::dim_parquet::DIMParquet;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::a::key_schema_version::KEY_SCHEMA_VERSION;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::checksum_of::checksum_of;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::kv_with::kv_with;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_kv::write_kv;
use std::convert::From;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn read_info_converts_schema_version() {
    let mut expected = headerParquet(0);
    expected.schema_version = 7;
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    let bytes = write_kv(&kv_with(KEY_SCHEMA_VERSION, "7"), DIMParquet, &rows(1), 8);
    assert_eq!(d.read_info(& bytes).unwrap().schema_version, 7);
    let big = u64::from(u32::MAX) + 1;
    let mut expected = headerParquet(0);
    expected.schema_version = big;
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    let bytes = write_kv(
        &kv_with(KEY_SCHEMA_VERSION, &big.to_string()),
        DIMParquet,
        &rows(1),
        8,
    );
    let text = d.read_info(&bytes).unwrap_err();
    assert!(text.starts_with("invalid data:"), "{text}");
}
