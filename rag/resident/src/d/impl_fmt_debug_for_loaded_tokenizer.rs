use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_schema::TokenizerSchema;
use std::fmt;

impl fmt::Debug for LoadedTokenizer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedTokenizer")
            .field("id", &self.id)
            .field("schema", &self.schema)
            .field("max_seq_len", &self.max_seq_len)
            .field("pad_token", &self.pad_token)
            .field("pad_token_id", &self.pad_token_id)
            .field("normalization", &self.normalization)
            .finish()
    }
}
