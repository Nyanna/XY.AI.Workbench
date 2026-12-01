use crate::b::resolved_normalization::ResolvedNormalization;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::tokenizer_source::TokenizerSource;
use std::option::Option::None;

impl TokenizerLoader {
    pub(crate) fn new(
        source: TokenizerSource,
        schema: TokenizerSchema,
        max_seq_len: usize,
    ) -> Self {
        Self {
            source,
            schema,
            max_seq_len,
            normalization: None,
        }
    }
}
