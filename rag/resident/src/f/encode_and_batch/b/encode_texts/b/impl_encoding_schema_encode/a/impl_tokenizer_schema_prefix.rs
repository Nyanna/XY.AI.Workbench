use crate::f::encode_and_batch::a::embed_mode::EmbedMode;
use crate::a::tokenizer_schema::TokenizerSchema;

impl TokenizerSchema {
    pub(crate) fn prefix(&self, mode: EmbedMode) -> &str {
        match mode {
            EmbedMode::Query => &self.query_prefix,
            EmbedMode::Passage => &self.passage_prefix,
        }
    }
}
