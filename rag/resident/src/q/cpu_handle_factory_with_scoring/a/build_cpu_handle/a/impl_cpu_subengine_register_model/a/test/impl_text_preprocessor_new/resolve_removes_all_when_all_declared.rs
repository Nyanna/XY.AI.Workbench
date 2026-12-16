use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn resolve_removes_all_when_all_declared() {
    let pre = TextPreprocessor::new(Some(UpperText::new(all_steps())));
    assert_eq!(pre.resolve(& all_steps()), ResolvedNormalization::default());
}
