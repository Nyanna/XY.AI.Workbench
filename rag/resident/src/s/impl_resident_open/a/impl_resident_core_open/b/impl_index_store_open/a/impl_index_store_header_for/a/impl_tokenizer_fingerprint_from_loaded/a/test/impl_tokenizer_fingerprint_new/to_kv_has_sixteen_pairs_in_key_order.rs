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
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
use std::collections::HashMap;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn to_kv_has_sixteen_pairs_in_key_order() {
    let kv = headerIndex().to_kv();
    let got: Vec<&str> = kv.iter().map(|(k, _)| k.as_str()).collect();
    assert_eq!(
        got, [KEY_SCHEMA_VERSION, KEY_MAX_STAMP, KEY_HASH_ALGORITHM, KEY_HASH_VERSION,
        KEY_MODEL_ID, KEY_MODEL_REVISION, KEY_DIMENSION, KEY_POOLING, KEY_NORMALIZATION,
        KEY_QUERY_PREFIX, KEY_PASSAGE_PREFIX, KEY_STORAGE_DTYPE, KEY_COMPUTE_DTYPE,
        KEY_MAX_SEQ_LEN, KEY_TOKENIZER_FINGERPRINT, KEY_PREPROCESSING_ID]
    );
    let map: HashMap<_, _> = kv.into_iter().collect();
    assert_eq!(map[KEY_SCHEMA_VERSION], "2");
    assert_eq!(map[KEY_HASH_ALGORITHM], "fast_64_bit");
    assert_eq!(map[KEY_POOLING], "masked_mean");
    assert_eq!(map[KEY_STORAGE_DTYPE], "F16");
    assert_eq!(map[KEY_TOKENIZER_FINGERPRINT], "fnv1a64:000000000000002a");
}
