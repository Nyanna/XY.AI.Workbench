use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::same::same;
use std::option::Option::None;

#[test]
fn loader_without_external_returns_params() {
    let loader = NormalizerLoader::new(all_steps(), TextPreprocessor::new(None));
    let resolved = loader.load().unwrap();
    assert!(same(resolved, all_steps()));
}
