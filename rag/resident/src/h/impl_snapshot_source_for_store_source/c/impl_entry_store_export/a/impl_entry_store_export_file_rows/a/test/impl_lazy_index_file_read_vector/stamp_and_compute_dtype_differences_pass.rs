#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::dim_parquet::DIMParquet;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::a::key_compute_dtype::KEY_COMPUTE_DTYPE;
use crate::a::key_max_stamp::KEY_MAX_STAMP;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::kv_with::kv_with;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_kv::write_kv;
use std::cmp::PartialEq;
use std::convert::Into;
use std::option::Option::Some;

#[test]
fn stamp_and_compute_dtype_differences_pass() {
    let mut kv = kv_with(KEY_MAX_STAMP, "77");
    for pair in kv.iter_mut() {
        if pair.0 == KEY_COMPUTE_DTYPE {
            pair.1 = "cpu=F16,gpu=F32".into();
        }
    }
    let bytes = write_kv(&kv, DIMParquet, &rows(2), 8);
    let info = decoder().read_info(&bytes).unwrap();
    assert_eq!(info.stored_max_stamp, Some(77));
}
