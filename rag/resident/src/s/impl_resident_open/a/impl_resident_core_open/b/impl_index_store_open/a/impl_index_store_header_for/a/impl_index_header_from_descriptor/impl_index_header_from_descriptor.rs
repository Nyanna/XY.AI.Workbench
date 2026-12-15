use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type::DTypeD;
use crate::a::expected_pooling::EXPECTED_POOLING;
use crate::a::expected_positive::EXPECTED_POSITIVE;
use crate::b::format_error::FormatError;
use crate::b::hash_algorithm::HASH_ALGORITHM;
use crate::a::hash_version::HASH_VERSION;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::key_pooling::KEY_POOLING;
use crate::a::key_storage_dtype::KEY_STORAGE_DTYPE;
use crate::a::mismatch::Mismatch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_index_header_from_descriptor::a::schema_version_index::SCHEMA_VERSIONIndex;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::pooling::Pooling::Cls;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;
use crate::b::format_error::FormatError::SchemaIncompatible;

impl IndexHeader {
    pub(crate) fn from_descriptor(
        d: &ModelDescriptor,
        model_revision: &str,
        tokenizer_fingerprint: TokenizerFingerprint,
        preprocessing_id: &str,
    ) -> Result<IndexHeader, FormatError> {
        let mut mismatches = Vec::new();
        if d.dimension == 0 {
            mismatches.push(Mismatch::new(KEY_DIMENSION, EXPECTED_POSITIVE, "0"));
        }
        let pooling = match d.pooling {
            Mean | PerToken => Some(d.pooling),
            Cls => {
                mismatches.push(Mismatch::new(KEY_POOLING, EXPECTED_POOLING, "cls"));
                None
            }
        };
        if d.storage_dtype != DTypeD::F16 {
            mismatches
                .push(
                    Mismatch::new(
                        KEY_STORAGE_DTYPE,
                        DTypeD::F16.to_safetensors(),
                        d.storage_dtype.to_safetensors(),
                    ),
                );
        }
        let Some(pooling) = pooling else {
            return Err(SchemaIncompatible {
                mismatches,
            });
        };
        if !mismatches.is_empty() {
            return Err(SchemaIncompatible {
                mismatches,
            });
        }
        Ok(IndexHeader {
            schema_version: SCHEMA_VERSIONIndex,
            max_stamp: 0,
            hash_algorithm: HASH_ALGORITHM,
            hash_version: HASH_VERSION,
            model_id: d.model_id.clone(),
            model_revision: model_revision.to_owned(),
            dimension: d.dimension,
            pooling,
            normalization: d.normalization,
            query_prefix: d.query_prefix.clone(),
            passage_prefix: d.passage_prefix.clone(),
            storage_dtype: d.storage_dtype,
            compute_dtype: format!(
                "cpu={},gpu={}", d.compute_dtypes.cpu.to_safetensors(), d.compute_dtypes
                .gpu.to_safetensors()
            ),
            max_seq_len: d.max_seq_len,
            tokenizer_fingerprint,
            preprocessing_id: preprocessing_id.to_owned(),
        })
    }
}
