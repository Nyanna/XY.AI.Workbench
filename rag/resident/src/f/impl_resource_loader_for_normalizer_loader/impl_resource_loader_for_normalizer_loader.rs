use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::d::text_preprocessor::TextPreprocessor;
use log::debug;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl ResourceLoader<ResolvedNormalization> for NormalizerLoader {
    fn load(&self) -> Result<ResolvedNormalization, String> {
        let resolved = self.preprocessor.resolve(&self.params);
        debug!("resolved tokenizer normalization: {:?}", resolved);
        Ok(resolved)
    }
}
