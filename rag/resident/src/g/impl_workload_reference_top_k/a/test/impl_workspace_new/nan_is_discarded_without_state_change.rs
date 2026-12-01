use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;

#[test]
fn nan_is_discarded_without_state_change() {
    let mut t = TopK::new(2);
    assert!(t.push(1, 1.0));
    assert!(!t.push(2, f32::NAN));
    assert_eq!(t.len(), 1);
    let mut full = TopK::new(1);
    full.push(1, 1.0);
    assert!(!full.push(0, f32::NAN));
    assert_eq!(pairs(&full.into_sorted_vec()), vec![(1, 1.0)]);
}
