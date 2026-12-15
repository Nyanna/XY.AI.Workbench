use crate::a::normalize_error::NormalizeError;
use crate::c::text_normalizer::TextNormalizer;
use crate::d::text_preprocessor::TextPreprocessor;
use log::warn;
use std::borrow::Cow::Borrowed;
use std::borrow::Cow;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;

impl TextPreprocessor {
    pub(crate) fn apply<'a>(&self, text: &'a str) -> Result<Cow<'a, str>, NormalizeError> {
        match &self.external {
            None => Ok(Borrowed(text)),
            Some(normalizer) => {
                normalizer
                    .normalize(text)
                    .inspect_err(|error| {
                        warn!("external normalizer failed: {}", error.0);
                    })
            }
        }
    }
}
