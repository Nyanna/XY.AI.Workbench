use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::path_id::path_id;
use crate::b::read_tokenizer::read_tokenizer;
use std::option::Option::None;
use std::path::Path;
use std::result::Result;

impl LoadedTokenizer {
    pub(crate) fn from_file(
        path: &Path,
        schema: TokenizerSchema,
        max_seq_len: usize,
    ) -> Result<Self, TokenizerLoadError> {
        Self::assemble(read_tokenizer(path)?, path_id(path), schema, max_seq_len, None)
    }
}
