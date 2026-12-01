use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::d::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
use std::result::Result::Err;

#[test]
fn empty_latches_and_unlock_releases() {
    let s = ProfileSelector::new();
    assert_eq!(s.select(0.5, &[]), Err(SelectionError::NoActiveProfile));
    assert!(s.is_locked());
    let ps = vec![prof(0.5)];
    assert_eq!(s.select(0.5, &ps), Err(SelectionError::NoActiveProfile));
    assert_eq!(s.select(f64::NAN, &ps), Err(SelectionError::InvalidPrecision));
    assert!(s.is_locked());
    assert!(s.unlock());
    assert!(!s.unlock());
    assert!(s.select(0.5, &ps).is_ok());
    assert!(!s.is_locked());
}
