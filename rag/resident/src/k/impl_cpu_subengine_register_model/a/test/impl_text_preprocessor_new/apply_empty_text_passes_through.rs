use crate::d::impl_text_normalizer_for_identity_normalizer::a::identity_normalizer::IdentityNormalizer;
use crate::a::normalize_error::NormalizeError;
use crate::d::text_preprocessor::TextPreprocessor;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn apply_empty_text_passes_through() {
    assert_eq!(TextPreprocessor::new(None).apply("").unwrap(), "");
    let pre = TextPreprocessor::new(Some(Arc::new(IdentityNormalizer)));
    assert_eq!(pre.apply("").unwrap(), "");
}
