use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::tokenizer_source::TokenizerSource::Loaded;
use std::string::String;
use tokenizers::Tokenizer;

impl TokenizerLoader {
    pub(crate) fn from_tokenizer(
        tokenizer: Tokenizer,
        id: String,
        schema: TokenizerSchema,
        max_seq_len: usize,
    ) -> Self {
        Self::new(
            Loaded {
                tokenizer,
                id,
            },
            schema,
            max_seq_len,
        )
    }
}
