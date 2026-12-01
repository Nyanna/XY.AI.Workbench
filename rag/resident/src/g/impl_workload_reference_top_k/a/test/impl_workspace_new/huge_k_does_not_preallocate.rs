use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;

#[test]
fn huge_k_does_not_preallocate() {
    let mut t = TopK::new(usize::MAX);
    t.push(1, 1.0);
    t.push(0, 2.0);
    assert_eq!(pairs(&t.into_sorted_vec()), vec![(0, 2.0), (1, 1.0)]);
}
