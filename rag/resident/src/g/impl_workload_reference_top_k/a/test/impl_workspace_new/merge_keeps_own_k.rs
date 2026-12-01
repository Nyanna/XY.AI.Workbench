use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;

#[test]
fn merge_keeps_own_k() {
    let mut a = TopK::new(2);
    a.extend([(1, 1.0), (2, 2.0)]);
    let mut b = TopK::new(5);
    b.extend([(3, 3.0), (4, 4.0), (5, 0.0)]);
    a.merge(b);
    assert_eq!(a.k(), 2);
    assert_eq!(pairs(&a.into_sorted_vec()), vec![(4, 4.0), (3, 3.0)]);
}
