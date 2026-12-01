use crate::c::text_normalizer::TextNormalizer;
use std::clone::Clone;
use std::option::Option;
use std::sync::Arc;

#[derive(Clone)]
pub(crate) struct TextPreprocessor {
    pub(crate) external: Option<Arc<dyn TextNormalizer>>,
}
