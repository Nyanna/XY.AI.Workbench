use crate::c::loaded_tokenizer::LoadedTokenizer;

impl LoadedTokenizer {
    pub(crate) fn id(&self) -> &str {
        &self.id
    }
}
