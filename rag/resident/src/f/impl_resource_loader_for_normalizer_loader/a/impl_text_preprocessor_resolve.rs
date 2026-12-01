use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::c::text_normalizer::TextNormalizer;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::a::unicode_form::UnicodeForm;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;

impl TextPreprocessor {
    pub(crate) fn resolve(&self, params: &NormalizationParams) -> ResolvedNormalization {
        let performed = match &self.external {
            Some(normalizer) => normalizer.performed_steps(),
            None => NormalizationParams::default(),
        };
        ResolvedNormalization {
            unicode_form: if performed.unicode_form != UnicodeForm::None {
                UnicodeForm::None
            } else {
                params.unicode_form
            },
            lowercase: params.lowercase && !performed.lowercase,
            strip_accents: params.strip_accents && !performed.strip_accents,
        }
    }
}
