use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::a::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
use std::ops::Index;

#[test]
fn equal_positions_take_first() {
    let s = ProfileSelector::new();
    let ps = vec![prof(128), prof(128)];
    let r = s.select(Precision::new(128), &ps).unwrap();
    assert!(std::ptr::eq(r, & ps[0]));
}
