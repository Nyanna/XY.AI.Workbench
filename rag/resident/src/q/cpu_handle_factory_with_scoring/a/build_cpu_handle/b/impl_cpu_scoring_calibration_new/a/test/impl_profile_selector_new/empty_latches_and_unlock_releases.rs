use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::a::impl_profile_selector_new::tests::prof::prof;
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
