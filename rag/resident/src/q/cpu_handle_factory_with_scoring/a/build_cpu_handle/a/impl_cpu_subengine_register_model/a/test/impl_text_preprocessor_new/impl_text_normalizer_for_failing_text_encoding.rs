use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::failing_text_encoding::FailingTextEncoding;
use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use std::borrow::Cow::Borrowed;
use std::borrow::Cow;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl TextNormalizer for FailingTextEncoding {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        if text.contains("bad") {
            Err(NormalizeError("boom".to_string()))
        } else {
            Ok(Borrowed(text))
        }
    }
}
