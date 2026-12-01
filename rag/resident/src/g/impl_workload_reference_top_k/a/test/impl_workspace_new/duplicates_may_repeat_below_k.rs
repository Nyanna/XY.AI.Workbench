use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::sorted_topk::sortedTopk;

#[test]
fn duplicates_may_repeat_below_k() {
    let hits = sortedTopk(3, &[(4, 1.0), (4, 1.0)]);
    assert_eq!(pairs(&hits), vec![(4, 1.0), (4, 1.0)]);
}
