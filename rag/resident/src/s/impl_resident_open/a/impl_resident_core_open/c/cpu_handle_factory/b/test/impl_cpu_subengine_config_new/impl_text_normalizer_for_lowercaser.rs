use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_config_new::tests::lowercaser::Lowercaser;
use crate::b::normalization_params::NormalizationParams;
use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use std::borrow::Cow;
use std::default::Default;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::borrow::Cow::Owned;

impl TextNormalizer for Lowercaser {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        if text.contains("fail") {
            return Err(NormalizeError("rejected".to_string()));
        }
        Ok(Owned(text.to_lowercase()))
    }

    fn performed_steps(&self) -> NormalizationParams {
        NormalizationParams {
            lowercase: true,
            ..NormalizationParams::default()
        }
    }
}
