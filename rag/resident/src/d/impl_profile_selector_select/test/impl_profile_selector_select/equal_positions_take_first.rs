use crate::a::precision::Precision;
use crate::a::profile_selector::ProfileSelector;
#[cfg(test)]
use crate::d::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
#[test]
fn equal_positions_take_first() {
    let s = ProfileSelector::new();
    let ps = vec![prof(128), prof(128)];
    let r = s.select(Precision::new(128), &ps).unwrap();
    assert!(std::ptr::eq(r, & ps[0]));
}
