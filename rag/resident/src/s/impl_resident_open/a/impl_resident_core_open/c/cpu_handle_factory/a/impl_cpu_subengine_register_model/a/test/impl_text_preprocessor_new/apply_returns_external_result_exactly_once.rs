use crate::b::normalization_params::NormalizationParams;
use crate::a::normalize_error::NormalizeError;
use crate::d::text_preprocessor::TextPreprocessor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn apply_returns_external_result_exactly_once() {
    let upper = UpperText::new(NormalizationParams::default());
    let pre = TextPreprocessor::new(Some(upper.clone()));
    assert_eq!(pre.apply("abc").unwrap(), "ABC");
    assert_eq!(upper.calls.load(Ordering::SeqCst), 1);
}
