use crate::c::loaded_tokenizer::LoadedTokenizer;
use tokenizers::Tokenizer;

impl LoadedTokenizer {
    pub(crate) fn tokenizer(&self) -> &Tokenizer {
        &self.tokenizer
    }
}
