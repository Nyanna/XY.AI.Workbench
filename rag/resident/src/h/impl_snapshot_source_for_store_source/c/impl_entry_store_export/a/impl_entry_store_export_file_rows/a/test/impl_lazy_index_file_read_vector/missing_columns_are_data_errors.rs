use crate::c::decode_error::DecodeError;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::assert_data::assert_data;
use crate::d::load_metadata::load_metadata;
use crate::d::root_indices::root_indices;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;

#[test]
fn missing_columns_are_data_errors() {
    let bytes = write_fileParquet(4, &rows(4), 8);
    let meta = load_metadata(&bytes).unwrap();
    assert_data(root_indices(&meta, &["nope"]));
}
