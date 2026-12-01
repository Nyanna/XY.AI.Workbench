use crate::b::normalization_params::NormalizationParams;
use crate::d::text_preprocessor::TextPreprocessor;

/// Lazy loader of the tokenizer-normalizer config. CPU only, no I/O.
pub(crate) struct NormalizerLoader {
    pub(crate) params: NormalizationParams,
    pub(crate) preprocessor: TextPreprocessor,
}

#[cfg(test)]
#[path = "test/normalizer_loader.rs"]
mod tests;
