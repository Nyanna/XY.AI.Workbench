use crate::c::loaded_tokenizer::LoadedTokenizer;

impl LoadedTokenizer {
    pub(crate) fn max_seq_len(&self) -> usize {
        self.max_seq_len
    }
}
