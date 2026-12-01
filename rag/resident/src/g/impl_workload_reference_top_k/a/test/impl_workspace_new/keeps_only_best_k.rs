use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::sorted_topk::sortedTopk;

#[test]
fn keeps_only_best_k() {
    let hits = sortedTopk(2, &[(1, 1.0), (2, 3.0), (3, 2.0), (4, 0.0)]);
    assert_eq!(pairs(&hits), vec![(2, 3.0), (3, 2.0)]);
}
