use crate::a::d_type_d::DTypeD;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IndexHeader {
    pub(crate) schema_version: u64,
    pub(crate) max_stamp: u64,
    pub(crate) hash_algorithm: HashAlgorithm,
    pub(crate) hash_version: u64,
    pub(crate) model_id: String,
    pub(crate) model_revision: String,
    pub(crate) dimension: usize,
    pub(crate) pooling: Pooling,
    pub(crate) normalization: Normalization,
    pub(crate) query_prefix: String,
    pub(crate) passage_prefix: String,
    pub(crate) storage_dtype: DTypeD,
    pub(crate) compute_dtype: String,
    pub(crate) max_seq_len: usize,
    pub(crate) tokenizer_fingerprint: TokenizerFingerprint,
    pub(crate) preprocessing_id: String,
}

#[cfg(test)]
#[path = "test/index_header.rs"]
mod tests;
