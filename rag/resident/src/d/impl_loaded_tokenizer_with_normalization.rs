use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::tokenizer_load_error::TokenizerLoadError;
use crate::c::extend_normalizer::extend_normalizer::extend_normalizer;
use std::result::Result::Ok;
use std::result::Result;
impl LoadedTokenizer {
    /// Extends the tokenizer's normalizer with the configured steps; consumes self so it runs before sharing.
    pub(crate) fn with_normalization(
        mut self,
        n: ResolvedNormalization,
    ) -> Result<Self, TokenizerLoadError> {
        extend_normalizer(&mut self.tokenizer, &self.id, n)?;
        self.normalization = n;
        let _ = self.chunking_tokenizer.take();
        Ok(self)
    }
}
