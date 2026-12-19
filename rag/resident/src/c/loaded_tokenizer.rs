use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_schema::TokenizerSchema;
use std::string::String;
use tokenizers::Tokenizer;
use std::sync::OnceLock;
/// Ready tokenizer: padding off, truncation set, pad token known. Immutable after construction.
pub(crate) struct LoadedTokenizer {
    pub(crate) tokenizer: Tokenizer,
    pub(crate) chunking_tokenizer: OnceLock<Result<Tokenizer, String>>,
    pub(crate) id: String,
    pub(crate) schema: TokenizerSchema,
    pub(crate) max_seq_len: usize,
    pub(crate) pad_token: String,
    pub(crate) pad_token_id: u32,
    pub(crate) normalization: ResolvedNormalization,
}
