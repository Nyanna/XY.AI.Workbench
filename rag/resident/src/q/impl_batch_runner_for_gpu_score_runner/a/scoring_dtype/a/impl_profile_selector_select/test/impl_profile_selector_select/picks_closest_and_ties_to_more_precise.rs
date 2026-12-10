use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::a::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
use std::default::Default;
use std::ops::Fn;

#[test]
fn picks_closest_and_ties_to_more_precise() {
    let s = ProfileSelector::new();
    let ps = vec![prof(0), prof(128), prof(255)];
    let level = |wish: u8| s.select(Precision::new(wish), &ps).unwrap().position.level();
    assert_eq!(level(100), 128);
    assert_eq!(level(64), 128);
    assert_eq!(level(63), 0);
    assert_eq!(level(0), 0);
    assert_eq!(level(255), 255);
    assert_eq!(
        s.select(Precision::default(), & ps).unwrap().position, Precision::MOST_PRECISE
    );
}
