use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::fingerprint_index::fingerprintIndex;

pub(crate) fn headerIndex() -> IndexHeader {
    IndexHeader::from_descriptor(&descriptorIndex(), "rev-1", fingerprintIndex(), "prep").unwrap()
}
