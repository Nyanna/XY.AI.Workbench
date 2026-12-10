use crate::a::d_type::DType;
use crate::a::hash_algorithm_enum::HashAlgorithm;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::fingerprint_index::fingerprintIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;

#[test]
fn from_descriptor_derives_fields() {
    let d = descriptorIndex();
    let h = headerIndex();
    assert_eq!(h.schema_version, 2);
    assert_eq!(h.max_stamp, 0);
    assert_eq!(h.hash_algorithm, HashAlgorithm::Fast64);
    assert_eq!(h.hash_version, 1);
    assert_eq!(h.model_id, d.model_id);
    assert_eq!(h.model_revision, "rev-1");
    assert_eq!(h.dimension, d.dimension);
    assert_eq!(h.pooling, Pooling::Mean);
    assert_eq!(h.normalization, d.normalization);
    assert_eq!(h.query_prefix, "query: ");
    assert_eq!(h.passage_prefix, "passage: ");
    assert_eq!(h.storage_dtype, DType::F16);
    assert_eq!(h.compute_dtype, "cpu=F32,gpu=F16");
    assert_eq!(h.max_seq_len, d.max_seq_len);
    assert_eq!(h.tokenizer_fingerprint, fingerprintIndex());
    assert_eq!(h.preprocessing_id, "prep");
    assert_eq!(h.vector_bytes(), d.dimension * 2);
}
