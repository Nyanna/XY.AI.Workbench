use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::d::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
use std::result::Result::Err;

#[test]
fn invalid_positions_do_not_latch() {
    let s = ProfileSelector::new();
    for bad in [f64::NAN, -0.1, 1.1] {
        let ps = vec![prof(0.5), prof(bad)];
        assert_eq!(s.select(0.5, &ps), Err(SelectionError::InvalidPrecision));
        assert!(!s.is_locked());
    }
}
