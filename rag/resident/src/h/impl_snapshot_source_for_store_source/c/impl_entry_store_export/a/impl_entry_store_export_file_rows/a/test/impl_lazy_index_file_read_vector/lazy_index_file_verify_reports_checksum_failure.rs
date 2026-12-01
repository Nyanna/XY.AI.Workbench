use crate::a::entry_id::EntryId;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::parquet_decoder::ParquetDecoder;
use crate::b::payload_index::PayloadIndex;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::open_parquet::openParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_temp_parquet::write_tempParquet;
use std::ops::Deref;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn lazy_index_file_verify_reports_checksum_failure() {
    let mut data = rows(5);
    data[2].checksum = Some(1);
    let path = write_tempParquet("badsum", &write_fileParquet(5, &data, 4));
    let strict = openParquet(&path, decoder(), true, true);
    let text = strict.ensure_open().unwrap_err().to_string();
    assert!(text.contains("checksum mismatch at row 2 (entry 30)"), "{text}");
    let lax = openParquet(&path, decoder(), true, false);
    lax.ensure_open().unwrap();
    assert_eq!(&* lax.read(EntryId(30)).vector, data[2].vector_bytes().as_slice());
    let _ = std::fs::remove_file(path);
}
