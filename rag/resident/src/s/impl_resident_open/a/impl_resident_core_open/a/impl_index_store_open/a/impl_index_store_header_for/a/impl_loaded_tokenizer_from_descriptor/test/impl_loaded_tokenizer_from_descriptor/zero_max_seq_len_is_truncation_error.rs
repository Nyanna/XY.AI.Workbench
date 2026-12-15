use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_tokenizer::baseTokenizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use std::cmp::PartialEq;

#[test]
fn zero_max_seq_len_is_truncation_error() {
    let err = LoadedTokenizer::from_tokenizer(baseTokenizer(), "x", schema(), 0).unwrap_err();
    assert!(matches!(err, TokenizerLoadError::Truncation { ref id, .. } if id == "x"));
}
