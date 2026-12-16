use crate::a::normalize_error::NormalizeError;
use crate::d::text_preprocessor::TextPreprocessor;
use std::borrow::Cow;
use std::option::Option::None;

#[test]
fn apply_without_external_borrows_input() {
    let pre = TextPreprocessor::new(None);
    let out = pre.apply("Ärger Straße").unwrap();
    assert!(matches!(out, Cow::Borrowed(_)));
    assert_eq!(out, "Ärger Straße");
}
