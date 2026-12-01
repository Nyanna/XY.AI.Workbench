use crate::c::loaded_tokenizer::LoadedTokenizer;

impl LoadedTokenizer {
    pub(crate) fn pad_token_id(&self) -> u32 {
        self.pad_token_id
    }
}
