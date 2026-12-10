use crate::a::d_type::DType;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_dimension::KEY_DIMENSION;
use crate::a::key_pooling::KEY_POOLING;
use crate::a::key_storage_dtype::KEY_STORAGE_DTYPE;
use crate::a::mismatch::Mismatch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::pooling::Pooling;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::fingerprint_index::fingerprintIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;

#[test]
fn from_descriptor_collects_all_violations() {
    let mut d = descriptorIndex();
    d.dimension = 0;
    d.pooling = Pooling::Cls;
    d.storage_dtype = DType::BF16;
    let m = incompatibleIndex(IndexHeader::from_descriptor(&d, "r", fingerprintIndex(), ""));
    assert_eq!(keys(& m), [KEY_DIMENSION, KEY_POOLING, KEY_STORAGE_DTYPE]);
}
