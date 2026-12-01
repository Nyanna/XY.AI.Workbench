use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_compute_dtype::KEY_COMPUTE_DTYPE;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::key_hash_algorithm::KEY_HASH_ALGORITHM;
use crate::a::key_hash_version::KEY_HASH_VERSION;
use crate::a::key_max_seq_len::KEY_MAX_SEQ_LEN;
use crate::a::key_max_stamp::KEY_MAX_STAMP;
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
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn sample_header() -> IndexHeader {
    
    let pairs: Vec<(String, String)> = [
        (KEY_SCHEMA_VERSION, "1"),
        (KEY_MAX_STAMP, "0"),
        (KEY_HASH_ALGORITHM, "fast_64_bit"),
        (KEY_HASH_VERSION, "1"),
        (KEY_MODEL_ID, "m"),
        (KEY_MODEL_REVISION, "r"),
        (KEY_DIMENSION, "384"),
        (KEY_POOLING, "masked_mean"),
        (KEY_NORMALIZATION, "l2"),
        (KEY_QUERY_PREFIX, "query: "),
        (KEY_PASSAGE_PREFIX, "passage: "),
        (KEY_STORAGE_DTYPE, "F16"),
        (KEY_COMPUTE_DTYPE, "cpu=F32,gpu=F16"),
        (KEY_MAX_SEQ_LEN, "512"),
        (KEY_TOKENIZER_FINGERPRINT, "fnv1a64:000000000000002a"),
        (KEY_PREPROCESSING_ID, "p"),
    ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    IndexHeader::from_kv(&pairs).expect("valid sample header")
}
