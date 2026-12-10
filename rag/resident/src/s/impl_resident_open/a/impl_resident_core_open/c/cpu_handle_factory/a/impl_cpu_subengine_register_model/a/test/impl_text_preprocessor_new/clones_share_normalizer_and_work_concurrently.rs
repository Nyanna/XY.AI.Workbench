use crate::b::normalization_params::NormalizationParams;
use crate::a::normalize_error::NormalizeError;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::same::same;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;

#[test]
fn clones_share_normalizer_and_work_concurrently() {
    let upper = UpperText::new(NormalizationParams::default());
    let pre = TextPreprocessor::new(Some(upper.clone()));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let pre = pre.clone();
            thread::spawn(move || {
                for _ in 0..100 {
                    assert_eq!(pre.apply("ab").unwrap(), "AB");
                    assert!(same(pre.resolve(& all_steps()), all_steps()));
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
    assert_eq!(upper.calls.load(Ordering::SeqCst), 800);
}
