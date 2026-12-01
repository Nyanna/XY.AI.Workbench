use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::a::unicode_form::UnicodeForm;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::upper_text::UpperText;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::all_steps::all_steps;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn resolve_removes_declared_unicode_form() {
    let steps = NormalizationParams {
        unicode_form: UnicodeForm::Nfc,
        ..Default::default()
    };
    let pre = TextPreprocessor::new(Some(UpperText::new(steps)));
    let resolved = pre.resolve(&all_steps());
    assert_eq!(resolved.unicode_form, UnicodeForm::None);
    assert!(resolved.lowercase);
    assert!(resolved.strip_accents);
}
