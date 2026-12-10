use crate::a::d_type::DType;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::c::fp32::fp32;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::scoring_dtype::tests::profile_scoring::profileScoring;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::scoring_dtype::scoring_dtype;
use std::default::Default;
use std::sync::atomic::Ordering;

#[test]
fn without_a_fitting_profile_the_storage_dtype_applies_and_the_selector_stays_open() {
    let selector = ProfileSelector::default();
    assert_eq!(scoring_dtype(&selector, &[], Precision::new(10), DType::F16), DType::F16);
    let profiles = [profileScoring(255, fp32())];
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(10), DType::F16), DType::F16);
    assert!(!selector.locked.load(Ordering::SeqCst), "an empty choice must not lock the model");
}
