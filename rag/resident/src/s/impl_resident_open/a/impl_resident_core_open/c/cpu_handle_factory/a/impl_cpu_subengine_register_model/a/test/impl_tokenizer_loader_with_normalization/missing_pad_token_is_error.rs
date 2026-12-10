use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::word_level_tokenizer::word_levelTokenizer;
use std::string::ToString;

#[test]
fn missing_pad_token_is_error() {
    let tokenizer = word_levelTokenizer(&[("[UNK]", 0), ("hello", 1)], "null");
    let err = LoadedTokenizer::from_tokenizer(tokenizer, "x", schema(), 4).unwrap_err();
    assert_eq!(err, TokenizerLoadError::NoPadToken { id : "x".to_string() });
}
