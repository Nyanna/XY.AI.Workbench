use crate::a::hit_topk::HitTopk;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::sorted_topk::sortedTopk;
use std::ops::Index;

#[test]
fn infinities_are_valid_and_signed_zeros_equal() {
    let hits = sortedTopk(
        4,
        &[(1, f32::NEG_INFINITY), (2, f32::INFINITY), (3, 0.0), (0, -0.0)],
    );
    assert_eq!(hits[0].offset, 2);
    assert_eq!(hits[1].offset, 0);
    assert_eq!(hits[2].offset, 3);
    assert_eq!(hits[3].offset, 1);
}
