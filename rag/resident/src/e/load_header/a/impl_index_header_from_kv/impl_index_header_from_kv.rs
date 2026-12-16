use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;
use crate::b::format_error::FormatError::SchemaIncompatible;
use crate::a::d_type_d::DTypeD;
use crate::a::expected_pooling::EXPECTED_POOLING;
use crate::b::format_error::FormatError;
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
use crate::e::load_header::a::impl_index_header_from_kv::a::kv_reader::KvReader;
use crate::a::layout_error::LayoutError;
use crate::a::mismatch::Mismatch;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use std::iter::Iterator;
use std::ops::FnOnce;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

impl IndexHeader {
    pub(crate) fn from_kv(pairs: &[(String, String)]) -> Result<IndexHeader, FormatError> {
        let mut r = KvReader {
            map: pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
            mismatches: Vec::new(),
        };
        let schema_version = r.number(KEY_SCHEMA_VERSION);
        let max_stamp = r.number(KEY_MAX_STAMP);
        let hash_algorithm = r
            .choice(
                KEY_HASH_ALGORITHM,
                EXPECTED_HASH_ALGORITHM,
                HashAlgorithm::from_text,
            );
        let hash_version = r.number(KEY_HASH_VERSION);
        let model_id = r.text(KEY_MODEL_ID);
        let model_revision = r.text(KEY_MODEL_REVISION);
        let dimension = r.dimension(KEY_DIMENSION);
        let pooling = r.choice(KEY_POOLING, EXPECTED_POOLING, pooling_from_text);
        let normalization = r
            .choice(KEY_NORMALIZATION, EXPECTED_NORMALIZATION, normalization_from_text);
        let query_prefix = r.text(KEY_QUERY_PREFIX);
        let passage_prefix = r.text(KEY_PASSAGE_PREFIX);
        let storage_dtype = r.choice(KEY_STORAGE_DTYPE, EXPECTED_DTYPE, dtype_from_text);
        let compute_dtype = r.text(KEY_COMPUTE_DTYPE);
        let max_seq_len = r.size(KEY_MAX_SEQ_LEN);
        let tokenizer_fingerprint = r
            .choice(
                KEY_TOKENIZER_FINGERPRINT,
                EXPECTED_FINGERPRINT,
                TokenizerFingerprint::parse,
            );
        let preprocessing_id = r.text(KEY_PREPROCESSING_ID);
        let header = (|| {
            Some(IndexHeader {
                schema_version: schema_version?,
                max_stamp: max_stamp?,
                hash_algorithm: hash_algorithm?,
                hash_version: hash_version?,
                model_id: model_id?,
                model_revision: model_revision?,
                dimension: dimension?,
                pooling: pooling?,
                normalization: normalization?,
                query_prefix: query_prefix?,
                passage_prefix: passage_prefix?,
                storage_dtype: storage_dtype?,
                compute_dtype: compute_dtype?,
                max_seq_len: max_seq_len?,
                tokenizer_fingerprint: tokenizer_fingerprint?,
                preprocessing_id: preprocessing_id?,
            })
        })();
        match header {
            Some(h) if r.mismatches.is_empty() => Ok(h),
            _ => {
                Err(SchemaIncompatible {
                    mismatches: r.mismatches,
                })
            }
        }
    }
}

pub(crate) const EXPECTED_DTYPE: &str = "F32|F16|BF16|U8|U32|I64";

pub(crate) const EXPECTED_FINGERPRINT: &str = "<algorithm>:<16 lowercase hex digits>";

pub(crate) const EXPECTED_HASH_ALGORITHM: &str = "fast_64_bit|fast_128_bit|cryptographic";

pub(crate) const EXPECTED_NORMALIZATION: &str = "l2|none";

pub(crate) fn dtype_from_text(s: &str) -> Option<DTypeD> {
    DTypeD::from_safetensors(s, KEY_STORAGE_DTYPE).ok()
}

pub(crate) fn normalization_from_text(s: &str) -> Option<Normalization> {
    match s {
        "l2" => Some(Normalization::L2),
        "none" => Some(Normalization::None),
        _ => None,
    }
}

pub(crate) fn pooling_from_text(s: &str) -> Option<Pooling> {
    match s {
        "masked_mean" => Some(Mean),
        "per_token" => Some(PerToken),
        _ => None,
    }
}

#[cfg(test)]
#[path = "test/impl_index_header_from_kv.rs"]
mod tests;
