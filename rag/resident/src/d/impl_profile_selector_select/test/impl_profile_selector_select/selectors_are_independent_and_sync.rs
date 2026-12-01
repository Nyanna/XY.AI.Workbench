use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::d::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn selectors_are_independent_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ProfileSelector>();
    let a = ProfileSelector::new();
    let b = ProfileSelector::new();
    let _ = a.select(0.5, &[]);
    assert!(a.is_locked());
    assert!(!b.is_locked());
    assert!(ProfileSelector::is_satisfiable(&[prof(0.0)]));
    assert!(!ProfileSelector::is_satisfiable(&[]));
}
