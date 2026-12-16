use crate::b::normalization_params::NormalizationParams;
use crate::a::normalize_error::NormalizeError;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::upper_text::UpperText;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::same::same;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn clones_share_normalizer_and_work_concurrently() {
    let upper = UpperText::new(NormalizationParams::default());
    let pre = TextPreprocessor::new(Some(upper.clone()));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let pre = pre.clone();
            spawn(move || {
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
