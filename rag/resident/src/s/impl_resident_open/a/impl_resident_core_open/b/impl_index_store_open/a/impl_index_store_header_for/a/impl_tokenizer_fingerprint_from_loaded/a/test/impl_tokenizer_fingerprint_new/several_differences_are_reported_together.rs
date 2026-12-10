#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::a::key_model_id::KEY_MODEL_ID;
use crate::a::key_passage_prefix::KEY_PASSAGE_PREFIX;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::decoder::decoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::kv_value::kv_value;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::kv_with::kv_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::mismatch_text::mismatch_text;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::rows::rows;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::write_kv::write_kv;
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
