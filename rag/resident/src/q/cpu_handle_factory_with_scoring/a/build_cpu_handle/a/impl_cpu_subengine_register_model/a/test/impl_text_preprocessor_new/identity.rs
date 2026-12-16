use crate::d::text_preprocessor::TextPreprocessor;
use std::option::Option::None;

pub(crate) fn identity() -> TextPreprocessor {
    TextPreprocessor::new(None)
}
