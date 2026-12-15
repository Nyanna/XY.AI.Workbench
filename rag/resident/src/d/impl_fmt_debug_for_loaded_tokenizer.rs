use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_schema::TokenizerSchema;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for LoadedTokenizer {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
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
