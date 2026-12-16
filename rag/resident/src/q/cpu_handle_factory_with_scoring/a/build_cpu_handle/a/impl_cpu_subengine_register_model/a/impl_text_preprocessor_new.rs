use crate::c::text_normalizer::TextNormalizer;
use crate::d::text_preprocessor::TextPreprocessor;
use std::option::Option;
use std::sync::Arc;

impl TextPreprocessor {
    pub(crate) fn new(external: Option<Arc<dyn TextNormalizer>>) -> Self {
        Self { external }
    }
}

#[cfg(test)]
#[path = "test/impl_text_preprocessor_new.rs"]
mod tests;
