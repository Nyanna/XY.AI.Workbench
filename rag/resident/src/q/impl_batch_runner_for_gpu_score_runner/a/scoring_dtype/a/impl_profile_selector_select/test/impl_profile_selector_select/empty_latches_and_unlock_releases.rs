use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::a::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
use std::result::Result::Err;

#[test]
fn empty_latches_and_unlock_releases() {
    let s = ProfileSelector::new();
    let wish = Precision::new(128);
    assert_eq!(s.select(wish, & []), Err(SelectionError::NoActiveProfile));
    assert!(s.is_locked());
    let ps = vec![prof(128)];
    assert_eq!(s.select(wish, & ps), Err(SelectionError::NoActiveProfile));
    assert!(s.is_locked());
    assert!(s.unlock());
    assert!(! s.unlock());
    assert!(s.select(wish, & ps).is_ok());
    assert!(! s.is_locked());
}
