use crate::b::index_header::IndexHeader;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::checksum_of::checksum_of;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::header_parquet::headerParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::open_parquet::openParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_temp_parquet::write_tempParquet;
use std::convert::Into;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn lazy_index_file_reports_binding_failure() {
    let path = write_tempParquet("binding", &write_fileParquet(5, &rows(3), 4));
    let mut expected = headerParquet(0);
    expected.model_id = "another-model".into();
    let d = ParquetDecoder::new(expected, Arc::new(checksum_of));
    let file = openParquet(&path, d, true, true);
    let text = file.ensure_open().unwrap_err().to_string();
    assert!(text.contains("Indexdatei nicht kompatibel:"), "{text}");
    assert!(text.contains("[model_id: erwartet 'another-model'"), "{text}");
    assert!(file.ensure_open().is_err());
    let _ = std::fs::remove_file(path);
}
