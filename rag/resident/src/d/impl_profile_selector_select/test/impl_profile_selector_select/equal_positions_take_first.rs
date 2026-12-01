use crate::a::name::Name;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::d::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
use std::ops::Index;

#[test]
fn equal_positions_take_first() {
    let s = ProfileSelector::new();
    let mut a = prof(0.5);
    a.config.clear();
    let ps = vec![a, prof(0.5)];
    let r = s.select(0.5, &ps).unwrap();
    assert!(std::ptr::eq(r, &ps[0]));
}
