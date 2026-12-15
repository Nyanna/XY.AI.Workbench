use crate::a::d_type::DTypeD;
use crate::b::format_error::FormatError;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::a::key_dimension::KEY_DIMENSION;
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
use crate::a::mismatch::Mismatch;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::tokenizer_fp_algorithm::TOKENIZER_FP_ALGORITHM;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;
use std::clone::Clone;
use std::ops::Index;
use std::string::ToString;
use crate::a::hash_algorithm_enum::HashAlgorithm::Fast128;
use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::PerToken;

#[test]
fn binding_reports_each_deviating_key_in_order() {
    let expected = headerIndex();
    let mut file = expected.clone();
    file.schema_version = 3;
    file.hash_algorithm = Fast128;
    file.hash_version = 3;
    file.model_id = "other".to_string();
    file.model_revision = "rev-2".to_string();
    file.dimension = 768;
    file.pooling = PerToken;
    file.normalization = None;
    file.query_prefix = "q".to_string();
    file.passage_prefix = "p".to_string();
    file.storage_dtype = DTypeD::F32;
    file.max_seq_len += 1;
    file.tokenizer_fingerprint = TokenizerFingerprint::new(TOKENIZER_FP_ALGORITHM, 1);
    file.preprocessing_id = "changed".to_string();
    let m = incompatibleIndex(file.check_binding(&expected));
    assert_eq!(
        keys(& m), [KEY_SCHEMA_VERSION, KEY_HASH_ALGORITHM, KEY_HASH_VERSION,
        KEY_MODEL_ID, KEY_MODEL_REVISION, KEY_DIMENSION, KEY_POOLING, KEY_NORMALIZATION,
        KEY_QUERY_PREFIX, KEY_PASSAGE_PREFIX, KEY_STORAGE_DTYPE, KEY_MAX_SEQ_LEN,
        KEY_TOKENIZER_FINGERPRINT, KEY_PREPROCESSING_ID]
    );
    assert_eq!(m[0].expected, "2");
    assert_eq!(m[0].found, "3");
    assert_eq!(m[3].expected, expected.model_id);
    assert_eq!(m[3].found, "other");
}
