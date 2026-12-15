use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::schema::schema;
use tokenizers::Tokenizer;

pub(crate) fn loadedTokenizer(tokenizer: Tokenizer, max_seq_len: usize) -> LoadedTokenizer {
    LoadedTokenizer::from_tokenizer(tokenizer, "test", schema(), max_seq_len).unwrap()
}
