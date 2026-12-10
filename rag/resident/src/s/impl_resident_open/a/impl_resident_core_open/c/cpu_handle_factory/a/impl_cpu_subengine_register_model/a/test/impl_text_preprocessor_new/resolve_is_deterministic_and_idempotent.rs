use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::a::unicode_form::UnicodeForm;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn resolve_is_deterministic_and_idempotent() {
    let steps = NormalizationParams {
        lowercase: true,
        ..Default::default()
    };
    let pre = TextPreprocessor::new(Some(UpperText::new(steps)));
    let first = pre.resolve(&all_steps());
    assert_eq!(first, pre.resolve(& all_steps()));
    let again = pre
        .resolve(
            &NormalizationParams {
                unicode_form: first.unicode_form,
                lowercase: first.lowercase,
                strip_accents: first.strip_accents,
            },
        );
    assert_eq!(first, again);
}
