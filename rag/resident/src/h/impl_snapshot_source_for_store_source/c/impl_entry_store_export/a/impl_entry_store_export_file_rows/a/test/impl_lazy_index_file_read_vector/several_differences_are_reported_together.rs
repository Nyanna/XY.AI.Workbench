#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::dim_parquet::DIMParquet;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::a::key_model_id::KEY_MODEL_ID;
use crate::a::key_passage_prefix::KEY_PASSAGE_PREFIX;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::row::Row;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::decoder::decoder;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::kv_value::kv_value;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::kv_with::kv_with;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::mismatch_text::mismatch_text;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::rows::rows;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::c::impl_entry_store_export::a::impl_entry_store_export_file_rows::a::impl_lazy_index_file_read_vector::tests::write_kv::write_kv;
use std::cmp::PartialEq;
use std::convert::Into;

#[test]
fn several_differences_are_reported_together() {
    let d = decoder();
    let mut kv = kv_with(KEY_MODEL_ID, "other");
    for pair in kv.iter_mut() {
        if pair.0 == KEY_PASSAGE_PREFIX {
            pair.1 = "p".into();
        }
    }
    let bytes = write_kv(&kv, DIMParquet, &rows(2), 8);
    let text = d.read_info(&bytes).unwrap_err();
    let wanted = mismatch_text(
        &[
            (KEY_MODEL_ID, kv_value(d.expected(), KEY_MODEL_ID), "other".into()),
            (KEY_PASSAGE_PREFIX, kv_value(d.expected(), KEY_PASSAGE_PREFIX), "p".into()),
        ],
    );
    assert_eq!(text, wanted);
}
