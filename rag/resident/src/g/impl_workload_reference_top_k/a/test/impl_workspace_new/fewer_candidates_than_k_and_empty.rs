use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::sorted_topk::sortedTopk;

#[test]
fn fewer_candidates_than_k_and_empty() {
    assert_eq!(sortedTopk(5, &[(1, 1.0)]).len(), 1);
    assert!(sortedTopk(5, &[]).is_empty());
}
