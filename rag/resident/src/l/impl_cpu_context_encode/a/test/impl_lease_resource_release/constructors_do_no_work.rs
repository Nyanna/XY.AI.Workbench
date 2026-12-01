use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::d::text_preprocessor::TextPreprocessor;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::upper_text::UpperText;
#[cfg(test)]
use crate::l::impl_cpu_context_encode::a::impl_lease_resource_release::tests::all_steps::all_steps;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn constructors_do_no_work() {
    let upper = UpperText::new(all_steps());
    let pre = TextPreprocessor::new(Some(upper.clone()));
    let _loader = NormalizerLoader::new(all_steps(), pre);
    assert_eq!(upper.calls.load(Ordering::SeqCst), 0);
}
