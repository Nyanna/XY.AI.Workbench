use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::d::text_preprocessor::TextPreprocessor;

impl NormalizerLoader {
    pub(crate) fn new(params: NormalizationParams, preprocessor: TextPreprocessor) -> Self {
        Self { params, preprocessor }
    }
}
