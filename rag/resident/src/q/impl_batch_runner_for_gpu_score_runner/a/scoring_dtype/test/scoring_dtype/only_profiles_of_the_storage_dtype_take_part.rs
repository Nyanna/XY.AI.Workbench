use crate::a::d_type::DType;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::scoring_dtype::tests::profile_scoring::profileScoring;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::scoring_dtype::scoring_dtype;
use std::default::Default;
use std::sync::atomic::Ordering;

#[test]
fn only_profiles_of_the_storage_dtype_take_part() {
    let selector = ProfileSelector::default();
    let profiles = [profileScoring(0, fp16()), profileScoring(255, fp32())];
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(255), DType::F16), DType::F16);
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(0), DType::F32), DType::F32);
    assert!(!selector.locked.load(Ordering::SeqCst));
}
