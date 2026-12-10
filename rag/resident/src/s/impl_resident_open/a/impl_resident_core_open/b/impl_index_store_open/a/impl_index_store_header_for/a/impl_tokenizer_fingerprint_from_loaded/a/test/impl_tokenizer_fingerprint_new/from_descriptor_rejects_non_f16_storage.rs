use crate::a::d_type::DType;
use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_storage_dtype::KEY_STORAGE_DTYPE;
use crate::a::mismatch::Mismatch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::fingerprint_index::fingerprintIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;
use std::ops::Index;

#[test]
fn from_descriptor_rejects_non_f16_storage() {
    let mut d = descriptorIndex();
    d.storage_dtype = DType::F32;
    let m = incompatibleIndex(IndexHeader::from_descriptor(&d, "r", fingerprintIndex(), ""));
    assert_eq!(keys(& m), [KEY_STORAGE_DTYPE]);
    assert_eq!(m[0].expected, "F16");
    assert_eq!(m[0].found, "F32");
}
