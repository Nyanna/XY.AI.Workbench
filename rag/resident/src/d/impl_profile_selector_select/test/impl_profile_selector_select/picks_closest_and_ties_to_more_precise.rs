use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::d::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;

#[test]
fn picks_closest_and_ties_to_more_precise() {
    let s = ProfileSelector::new();
    let ps = vec![prof(0.0), prof(0.5), prof(1.0)];
    assert_eq!(s.select(0.4, &ps).unwrap().position, 0.5);
    assert_eq!(s.select(0.25, &ps).unwrap().position, 0.5);
    assert_eq!(s.select(-5.0, &ps).unwrap().position, 0.0);
    assert_eq!(s.select(9.0, &ps).unwrap().position, 1.0);
}
