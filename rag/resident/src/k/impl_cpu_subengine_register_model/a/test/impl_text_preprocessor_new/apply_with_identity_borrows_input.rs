use crate::d::impl_text_normalizer_for_identity_normalizer::a::identity_normalizer::IdentityNormalizer;
use crate::a::normalize_error::NormalizeError;
use crate::d::text_preprocessor::TextPreprocessor;
use std::borrow::Cow;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn apply_with_identity_borrows_input() {
    let pre = TextPreprocessor::new(Some(Arc::new(IdentityNormalizer)));
    let out = pre.apply("abc").unwrap();
    assert!(matches!(out, Cow::Borrowed(_)));
}
