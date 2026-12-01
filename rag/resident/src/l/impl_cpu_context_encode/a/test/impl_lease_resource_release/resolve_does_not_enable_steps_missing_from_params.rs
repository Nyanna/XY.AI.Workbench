use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::upper_text::UpperText;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::all_steps::all_steps;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn resolve_does_not_enable_steps_missing_from_params() {
    let pre = TextPreprocessor::new(Some(UpperText::new(all_steps())));
    let resolved = pre.resolve(&NormalizationParams::default());
    assert_eq!(resolved, ResolvedNormalization::default());
}
