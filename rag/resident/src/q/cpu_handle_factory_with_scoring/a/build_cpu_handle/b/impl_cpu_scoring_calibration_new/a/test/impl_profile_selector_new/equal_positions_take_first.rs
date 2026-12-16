use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::a::impl_profile_selector_new::tests::prof::prof;
use std::ops::Index;

#[test]
fn equal_positions_take_first() {
    let s = ProfileSelector::new();
    let ps = vec![prof(128), prof(128)];
    let r = s.select(Precision::new(128), &ps).unwrap();
    assert!(std::ptr::eq(r, & ps[0]));
}
