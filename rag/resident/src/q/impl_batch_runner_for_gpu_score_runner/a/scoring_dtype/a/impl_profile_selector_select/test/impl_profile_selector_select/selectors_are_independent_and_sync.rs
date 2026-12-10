use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::profile_selector::ProfileSelector;
use crate::a::selection_error::SelectionError;
#[cfg(test)]
use crate::q::impl_batch_runner_for_gpu_score_runner::a::scoring_dtype::a::impl_profile_selector_select::impl_profile_selector_select::tests::prof::prof;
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
