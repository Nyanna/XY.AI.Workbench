#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::failing_text::FailingText;
use crate::a::normalize_error::NormalizeError;
use crate::d::text_preprocessor::TextPreprocessor;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn apply_propagates_error_unchanged() {
    let pre = TextPreprocessor::new(Some(Arc::new(FailingText)));
    assert_eq!(pre.apply("x"), Err(NormalizeError("bad input".into())));
    assert_eq!(pre.apply("x"), Err(NormalizeError("bad input".into())));
}
