use crate::b::normalization_params::NormalizationParams;
use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
use std::borrow::Cow;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::borrow::Cow::Owned;
use std::sync::atomic::Ordering::SeqCst;

impl TextNormalizer for UpperText {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        self.calls.fetch_add(1, SeqCst);
        Ok(Owned(text.to_uppercase()))
    }

    fn performed_steps(&self) -> NormalizationParams {
        self.steps
    }
}
