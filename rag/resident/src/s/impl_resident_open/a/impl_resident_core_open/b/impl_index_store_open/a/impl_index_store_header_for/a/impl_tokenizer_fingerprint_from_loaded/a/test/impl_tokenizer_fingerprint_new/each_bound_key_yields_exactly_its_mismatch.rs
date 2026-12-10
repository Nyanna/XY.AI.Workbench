#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::dim_parquet::DIMParquet;
use crate::a::file_info::FileInfo;
use crate::c::format_decoder::FormatDecoder;
use crate::b::index_header::IndexHeader;
use crate::a::key_hash_algorithm::KEY_HASH_ALGORITHM;
use crate::a::key_hash_version::KEY_HASH_VERSION;
use crate::a::key_max_seq_len::KEY_MAX_SEQ_LEN;
use crate::a::key_model_id::KEY_MODEL_ID;
use crate::a::key_model_revision::KEY_MODEL_REVISION;
use crate::a::key_normalization::KEY_NORMALIZATION;
use crate::a::key_passage_prefix::KEY_PASSAGE_PREFIX;
use crate::a::key_pooling::KEY_POOLING;
use crate::a::key_preprocessing_id::KEY_PREPROCESSING_ID;
use crate::a::key_query_prefix::KEY_QUERY_PREFIX;
use crate::a::key_schema_version::KEY_SCHEMA_VERSION;
use crate::a::key_storage_dtype::KEY_STORAGE_DTYPE;
use crate::a::key_tokenizer_fingerprint::KEY_TOKENIZER_FINGERPRINT;
use crate::c::parquet_decoder::ParquetDecoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::row::Row;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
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
use std::convert::Into;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn each_bound_key_yields_exactly_its_mismatch() {
    let d = decoder();
    let other_fp = TokenizerFingerprint::new(TOKENIZER_FP_ALGORITHM, 1);
    let cases: Vec<(&str, String)> = vec![
        (KEY_SCHEMA_VERSION, "3".into()), (KEY_HASH_ALGORITHM, "fast_128_bit".into()),
        (KEY_HASH_VERSION, "3".into()), (KEY_MODEL_ID, "other".into()),
        (KEY_MODEL_REVISION, "rev-2".into()), (KEY_POOLING, "per_token".into()),
        (KEY_NORMALIZATION, "none".into()), (KEY_QUERY_PREFIX, "q".into()),
        (KEY_PASSAGE_PREFIX, "p".into()), (KEY_STORAGE_DTYPE, "F32".into()),
        (KEY_MAX_SEQ_LEN, "999".into()), (KEY_TOKENIZER_FINGERPRINT, other_fp.as_str()
        .to_string()), (KEY_PREPROCESSING_ID, "changed".into()),
    ];
    for (key, value) in cases {
        let bytes = write_kv(&kv_with(key, &value), DIMParquet, &rows(2), 8);
        let text = d.read_info(&bytes).unwrap_err();
        let wanted = mismatch_text(&[(key, kv_value(d.expected(), key), value)]);
        assert_eq!(text, wanted, "{key}");
    }
}
