use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use std::convert::Into;
use std::option::Option::None;
use std::result::Result;
use std::string::String;
use tokenizers::Tokenizer;

impl LoadedTokenizer {
    pub(crate) fn from_tokenizer(
        tokenizer: Tokenizer,
        id: impl Into<String>,
        schema: TokenizerSchema,
        max_seq_len: usize,
    ) -> Result<Self, TokenizerLoadError> {
        Self::assemble(tokenizer, id.into(), schema, max_seq_len, None)
    }
}
