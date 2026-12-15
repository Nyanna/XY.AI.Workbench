use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::word_level_tokenizer::word_levelTokenizer;
use std::string::ToString;

#[test]
fn missing_pad_token_is_error() {
    let tokenizer = word_levelTokenizer(&[("[UNK]", 0), ("hello", 1)], "null");
    let err = LoadedTokenizer::from_tokenizer(tokenizer, "x", schema(), 4).unwrap_err();
    assert_eq!(err, TokenizerLoadError::NoPadToken { id : "x".to_string() });
}
