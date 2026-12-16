use crate::d::impl_text_normalizer_for_identity_normalizer::a::identity_normalizer::IdentityNormalizer;
use crate::b::normalization_params::NormalizationParams;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::same::same;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn resolve_without_external_equals_params() {
    let params = all_steps();
    assert!(same(TextPreprocessor::new(None).resolve(& params), params));
    let identity = TextPreprocessor::new(Some(Arc::new(IdentityNormalizer)));
    assert!(same(identity.resolve(& params), params));
    let none = NormalizationParams::default();
    assert!(same(identity.resolve(& none), none));
}
