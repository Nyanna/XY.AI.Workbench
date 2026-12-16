use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::Cls;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;
use crate::a::d_type_d::DTypeD;
use crate::a::hash_algorithm_enum::HashAlgorithm;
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
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::ops::Fn;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

impl IndexHeader {
    pub(crate) fn to_kv(&self) -> Vec<(String, String)> {
        let pair = |key: &str, value: String| (key.to_owned(), value);
        vec![
            pair(KEY_SCHEMA_VERSION, self.schema_version.to_string()),
            pair(KEY_MAX_STAMP, self.max_stamp.to_string()), pair(KEY_HASH_ALGORITHM,
            self.hash_algorithm.as_text().to_owned()), pair(KEY_HASH_VERSION, self
            .hash_version.to_string()), pair(KEY_MODEL_ID, self.model_id.clone()),
            pair(KEY_MODEL_REVISION, self.model_revision.clone()), pair(KEY_DIMENSION,
            self.dimension.to_string()), pair(KEY_POOLING, pooling_text(self.pooling)
            .to_owned()), pair(KEY_NORMALIZATION, normalization_text(self.normalization)
            .to_owned()), pair(KEY_QUERY_PREFIX, self.query_prefix.clone()),
            pair(KEY_PASSAGE_PREFIX, self.passage_prefix.clone()),
            pair(KEY_STORAGE_DTYPE, self.storage_dtype.to_safetensors().to_owned()),
            pair(KEY_COMPUTE_DTYPE, self.compute_dtype.clone()), pair(KEY_MAX_SEQ_LEN,
            self.max_seq_len.to_string()), pair(KEY_TOKENIZER_FINGERPRINT, self
            .tokenizer_fingerprint.as_str().to_owned(),), pair(KEY_PREPROCESSING_ID, self
            .preprocessing_id.clone()),
        ]
    }
}

pub(crate) fn normalization_text(n: Normalization) -> &'static str {
    match n {
        Normalization::L2 => "l2",
        None => "none",
    }
}

pub(crate) fn pooling_text(p: Pooling) -> &'static str {
    match p {
        Mean => "masked_mean",
        PerToken => "per_token",
        Cls => "cls",
    }
}
