#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::failing_text::FailingText;
use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use std::borrow::Cow;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result;

impl TextNormalizer for FailingText {
    fn normalize<'a>(&self, _text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        Err(NormalizeError("bad input".into()))
    }
}
