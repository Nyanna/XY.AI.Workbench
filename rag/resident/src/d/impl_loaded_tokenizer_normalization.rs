use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::b::resolved_normalization::ResolvedNormalization;

impl LoadedTokenizer {
    /// Config applied to the tokenizer's own normalizer (already reduced by the external normalizer's steps).
    pub(crate) fn normalization(&self) -> ResolvedNormalization {
        self.normalization
    }
}
