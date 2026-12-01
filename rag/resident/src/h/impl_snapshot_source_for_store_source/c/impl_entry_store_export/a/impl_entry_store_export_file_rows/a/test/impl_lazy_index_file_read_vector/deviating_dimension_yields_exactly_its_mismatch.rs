use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::kv_with::kv_with;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::mismatch_text::mismatch_text;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows_with_dim::rows_with_dim;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_kv::write_kv;
use std::convert::Into;

#[test]
fn deviating_dimension_yields_exactly_its_mismatch() {
    let d = decoder();
    let kv = kv_with(KEY_DIMENSION, "8");
    let bytes = write_kv(&kv, 8, &rows_with_dim(2, 8), 8);
    let text = d.read_info(&bytes).unwrap_err();
    assert_eq!(text, mismatch_text(& [(KEY_DIMENSION, "4".into(), "8".into())]));
}
