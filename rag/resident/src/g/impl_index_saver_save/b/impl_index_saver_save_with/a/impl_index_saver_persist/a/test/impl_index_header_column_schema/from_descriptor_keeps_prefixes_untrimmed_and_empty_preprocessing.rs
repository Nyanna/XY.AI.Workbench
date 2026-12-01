use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::descriptor_index::descriptorIndex;
#[cfg(test)]
use crate::g::impl_index_saver_save::b::impl_index_saver_save_with::a::impl_index_saver_persist::a::impl_index_header_column_schema::tests::fingerprint_index::fingerprintIndex;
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
