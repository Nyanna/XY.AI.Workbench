use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::c::tokenizer_loader::TokenizerLoader;
use std::option::Option::Some;
use std::sync::Arc;

impl TokenizerLoader {
    /// Config source for the tokenizer's own normalizer; the external `TextNormalizer` is not involved here.
    pub(crate) fn with_normalization(
        mut self,
        source: Arc<dyn ResourceLoader<ResolvedNormalization>>,
    ) -> Self {
        self.normalization = Some(source);
        self
    }
}

#[cfg(test)]
#[path = "test/impl_tokenizer_loader_with_normalization.rs"]
mod tests;
