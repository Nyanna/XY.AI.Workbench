use crate::c::loaded_tokenizer::LoadedTokenizer;

impl LoadedTokenizer {
    pub(crate) fn pad_token(&self) -> &str {
        &self.pad_token
    }
}
