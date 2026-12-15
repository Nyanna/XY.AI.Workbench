use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::tokenizer_source::TokenizerSource;
use std::path::PathBuf;
use crate::a::tokenizer_source::TokenizerSource::File;

impl TokenizerLoader {
    pub(crate) fn from_file(
        path: PathBuf,
        schema: TokenizerSchema,
        max_seq_len: usize,
    ) -> Self {
        Self::new(File(path), schema, max_seq_len)
    }
}
