use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;

#[test]
fn tie_on_score_prefers_lower_offset() {
    let mut t = TopK::new(1);
    assert!(t.push(10, 1.0));
    assert!(!t.push(11, 1.0));
    assert!(t.push(9, 1.0));
    assert_eq!(pairs(&t.into_sorted_vec()), vec![(9, 1.0)]);
}
