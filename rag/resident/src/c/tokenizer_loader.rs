use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::a::tokenizer_schema::TokenizerSchema;
use crate::a::tokenizer_source::TokenizerSource;
use std::option::Option;
use std::sync::Arc;

/// Lazy loader for `ResourceRegistry<LoadedTokenizer>`. Construction does no I/O.
pub(crate) struct TokenizerLoader {
    pub(crate) source: TokenizerSource,
    pub(crate) schema: TokenizerSchema,
    pub(crate) max_seq_len: usize,
    pub(crate) normalization: Option<Arc<dyn ResourceLoader<ResolvedNormalization>>>,
}

#[cfg(test)]
#[path = "test/tokenizer_loader.rs"]
mod tests;
