use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::tokenizer_schema::TokenizerSchema;

impl LoadedTokenizer {
    pub(crate) fn schema(&self) -> &TokenizerSchema {
        &self.schema
    }
}
