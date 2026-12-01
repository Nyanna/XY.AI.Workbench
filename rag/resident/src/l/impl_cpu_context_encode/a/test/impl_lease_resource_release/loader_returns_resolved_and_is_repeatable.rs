use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::a::resource_loader::ResourceLoader;
use crate::d::text_preprocessor::TextPreprocessor;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::upper_text::UpperText;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::all_steps::all_steps;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn loader_returns_resolved_and_is_repeatable() {
    let steps = NormalizationParams {
        lowercase: true,
        ..Default::default()
    };
    let pre = TextPreprocessor::new(Some(UpperText::new(steps)));
    let expected = pre.resolve(&all_steps());
    let loader = NormalizerLoader::new(all_steps(), pre);
    assert_eq!(loader.load(), Ok(expected));
    assert_eq!(loader.load(), Ok(expected));
}
