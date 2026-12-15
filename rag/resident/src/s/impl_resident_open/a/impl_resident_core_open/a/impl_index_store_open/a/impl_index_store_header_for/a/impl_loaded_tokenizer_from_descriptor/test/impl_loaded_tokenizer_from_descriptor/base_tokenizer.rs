use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::base_vocab::BASE_VOCAB;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_loaded_tokenizer_from_descriptor::impl_loaded_tokenizer_from_descriptor::tests::word_level_tokenizer::word_levelTokenizer;
use tokenizers::Tokenizer;

pub(crate) fn baseTokenizer() -> Tokenizer {
    word_levelTokenizer(&BASE_VOCAB, "null")
}
