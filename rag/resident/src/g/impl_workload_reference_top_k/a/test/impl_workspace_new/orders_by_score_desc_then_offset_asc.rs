use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::sorted_topk::sortedTopk;

#[test]
fn orders_by_score_desc_then_offset_asc() {
    let hits = sortedTopk(10, &[(5, 1.0), (3, 2.0), (1, 1.0), (9, 2.0), (2, 0.5)]);
    assert_eq!(
        pairs(&hits),
        vec![(3, 2.0), (9, 2.0), (1, 1.0), (5, 1.0), (2, 0.5)]
    );
}
