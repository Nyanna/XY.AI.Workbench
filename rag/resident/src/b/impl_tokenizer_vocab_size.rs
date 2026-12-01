use crate::a::tokenizer::Tokenizer;

impl Tokenizer {
    pub(crate) fn vocab_size(&self) -> usize {
        self.inner.get_vocab_size(true)
    }
}
