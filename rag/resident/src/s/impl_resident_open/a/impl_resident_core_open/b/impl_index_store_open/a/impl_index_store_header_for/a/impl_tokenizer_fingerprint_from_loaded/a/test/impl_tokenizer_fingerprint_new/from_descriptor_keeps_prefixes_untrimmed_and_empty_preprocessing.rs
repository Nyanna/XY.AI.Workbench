use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::fingerprint_index::fingerprintIndex;
use std::string::String;
use std::string::ToString;

#[test]
fn from_descriptor_keeps_prefixes_untrimmed_and_empty_preprocessing() {
    let mut d = descriptorIndex();
    d.query_prefix = "  q ".to_string();
    d.passage_prefix = String::new();
    let h = IndexHeader::from_descriptor(&d, "", fingerprintIndex(), "").unwrap();
    assert_eq!(h.query_prefix, "  q ");
    assert_eq!(h.passage_prefix, "");
    assert_eq!(h.model_revision, "");
    assert_eq!(h.preprocessing_id, "");
}
