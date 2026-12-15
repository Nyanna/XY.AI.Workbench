use crate::a::tokenizer_tokenizer::TokenizerTokenizer;

impl TokenizerTokenizer {
    pub(crate) fn vocab_size(&self) -> usize {
        self.inner.get_vocab_size(true)
    }
}
