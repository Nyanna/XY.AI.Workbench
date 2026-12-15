use crate::a::d_type::DTypeD;
use crate::a::name::Name;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::c::fp16::fp16;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::scoring_dtype::tests::profile_scoring::profileScoring;
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::scoring_dtype::scoring_dtype;
use std::default::Default;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn a_locked_selector_falls_back_to_the_storage_dtype() {
    let selector = ProfileSelector::default();
    selector.locked.store(true, SeqCst);
    let profiles = [profileScoring(255, fp16())];
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(255), DTypeD::F16), DTypeD::F16);
}
