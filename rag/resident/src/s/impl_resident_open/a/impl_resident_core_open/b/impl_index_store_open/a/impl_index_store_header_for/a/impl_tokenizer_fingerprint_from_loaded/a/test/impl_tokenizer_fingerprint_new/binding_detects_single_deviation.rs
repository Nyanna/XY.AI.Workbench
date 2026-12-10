use crate::b::format_error::FormatError;
use crate::b::index_header::IndexHeader;
use crate::a::key_preprocessing_id::KEY_PREPROCESSING_ID;
use crate::a::mismatch::Mismatch;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::header_index::headerIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::incompatible_index::incompatibleIndex;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::impl_tokenizer_fingerprint_new::tests::keys::keys;
use std::clone::Clone;
use std::ops::Index;
use std::string::String;

#[test]
fn binding_detects_single_deviation() {
    let expected = headerIndex();
    let mut file = expected.clone();
    file.preprocessing_id = String::new();
    let m = incompatibleIndex(file.check_binding(&expected));
    assert_eq!(keys(& m), [KEY_PREPROCESSING_ID]);
    assert_eq!(m[0].expected, "prep");
    assert_eq!(m[0].found, "");
}
