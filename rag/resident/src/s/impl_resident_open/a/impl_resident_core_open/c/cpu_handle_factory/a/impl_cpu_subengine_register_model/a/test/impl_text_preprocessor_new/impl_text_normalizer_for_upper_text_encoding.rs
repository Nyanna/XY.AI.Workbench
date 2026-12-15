use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text_encoding::UpperTextEncoding;
use std::borrow::Cow;
use std::result::Result::Ok;
use std::result::Result;
use std::borrow::Cow::Owned;

impl TextNormalizer for UpperTextEncoding {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        Ok(Owned(text.replace("HELLO", "hello")))
    }
}
