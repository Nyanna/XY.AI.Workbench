use crate::a::col_vector::COL_VECTOR;
use crate::c::decode_error::DecodeError;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::assert_data::assert_data;
use crate::d::open_reader::a::chunk_ranges::chunk_ranges;
use crate::d::load_metadata::load_metadata;
use crate::d::root_indices::root_indices;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_file_parquet::write_fileParquet;

#[test]
fn column_chunks_outside_the_file_are_rejected() {
    let bytes = write_fileParquet(4, &rows(4), 8);
    let meta = load_metadata(&bytes).unwrap();
    let roots = root_indices(&meta, &[COL_VECTOR]).unwrap();
    assert_data(chunk_ranges(meta.metadata(), &[0], &roots, 10));
    assert_data(chunk_ranges(meta.metadata(), &[5], &roots, bytes.len() as u64));
}
