#[cfg(test)]
use crate::k::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::base_vocab::BASE_VOCAB;
#[cfg(test)]
use crate::k::impl_cpu_subengine_register_model::a::impl_tokenizer_loader_with_normalization::tests::word_level_tokenizer::word_levelTokenizer;
use tokenizers::Tokenizer;

pub(crate) fn baseTokenizer() -> Tokenizer {
    word_levelTokenizer(&BASE_VOCAB, "null")
}
