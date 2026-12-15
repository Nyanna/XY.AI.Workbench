use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::a::unicode_form::UnicodeForm;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
use std::default::Default;
use std::option::Option::Some;
use crate::a::unicode_form::UnicodeForm::Nfc;

#[test]
fn resolve_removes_declared_unicode_form() {
    let steps = NormalizationParams {
        unicode_form: Nfc,
        ..Default::default()
    };
    let pre = TextPreprocessor::new(Some(UpperText::new(steps)));
    let resolved = pre.resolve(&all_steps());
    assert_eq!(resolved.unicode_form, UnicodeForm::None);
    assert!(resolved.lowercase);
    assert!(resolved.strip_accents);
}
