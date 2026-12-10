use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::schema::schema;
use tokenizers::Tokenizer;

pub(crate) fn loadedTokenizer(tokenizer: Tokenizer, max_seq_len: usize) -> LoadedTokenizer {
    LoadedTokenizer::from_tokenizer(tokenizer, "test", schema(), max_seq_len).unwrap()
}
