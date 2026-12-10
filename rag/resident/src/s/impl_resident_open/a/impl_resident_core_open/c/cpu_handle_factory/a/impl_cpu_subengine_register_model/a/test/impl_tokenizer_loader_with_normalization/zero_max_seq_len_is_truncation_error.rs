use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_tokenizer::baseTokenizer;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;
use std::cmp::PartialEq;

#[test]
fn zero_max_seq_len_is_truncation_error() {
    let err = LoadedTokenizer::from_tokenizer(baseTokenizer(), "x", schema(), 0).unwrap_err();
    assert!(matches!(err, TokenizerLoadError::Truncation { ref id, .. } if id == "x"));
}
