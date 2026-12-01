use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::d::text_preprocessor::TextPreprocessor;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::all_steps::all_steps;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::same::same;
use std::option::Option::None;

#[test]
fn loader_without_external_returns_params() {
    let loader = NormalizerLoader::new(all_steps(), TextPreprocessor::new(None));
    let resolved = loader.load().unwrap();
    assert!(same(resolved, all_steps()));
}
