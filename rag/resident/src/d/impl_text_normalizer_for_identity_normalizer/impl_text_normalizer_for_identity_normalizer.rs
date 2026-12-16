use std::borrow::Cow::Borrowed;
use crate::d::impl_text_normalizer_for_identity_normalizer::a::identity_normalizer::IdentityNormalizer;
use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use std::borrow::Cow;
use std::result::Result::Ok;
use std::result::Result;

impl TextNormalizer for IdentityNormalizer {
    fn normalize<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        Ok(Borrowed(text))
    }
}
