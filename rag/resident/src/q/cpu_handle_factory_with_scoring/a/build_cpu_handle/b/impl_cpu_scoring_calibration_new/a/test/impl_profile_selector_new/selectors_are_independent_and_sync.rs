use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
use crate::q::cpu_handle_factory_with_scoring::a::build_cpu_handle::b::impl_cpu_scoring_calibration_new::a::impl_profile_selector_new::tests::prof::prof;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn selectors_are_independent_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ProfileSelector>();
    let a = ProfileSelector::new();
    let b = ProfileSelector::new();
    let _ = a.select(Precision::new(128), &[]);
    assert!(a.is_locked());
    assert!(! b.is_locked());
    assert!(ProfileSelector::is_satisfiable(& [prof(0)]));
    assert!(! ProfileSelector::is_satisfiable(& []));
}
