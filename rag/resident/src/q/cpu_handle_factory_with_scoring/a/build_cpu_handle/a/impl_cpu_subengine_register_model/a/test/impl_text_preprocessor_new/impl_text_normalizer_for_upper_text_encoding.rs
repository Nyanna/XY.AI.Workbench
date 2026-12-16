use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text_encoding::UpperTextEncoding;
use std::borrow::Cow::Owned;
use std::borrow::Cow;
use std::result::Result::Ok;
use std::result::Result;

impl TextNormalizer for UpperTextEncoding {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        Ok(Owned(text.replace("HELLO", "hello")))
    }
}
