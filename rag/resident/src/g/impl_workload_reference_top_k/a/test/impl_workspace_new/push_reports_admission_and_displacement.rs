use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;
#[cfg(test)]
use crate::g::impl_workload_reference_top_k::a::impl_workspace_new::tests::pairs::pairs;

#[test]
fn push_reports_admission_and_displacement() {
    let mut t = TopK::new(2);
    assert!(t.push(1, 1.0));
    assert!(t.push(2, 2.0));
    assert!(!t.push(3, 0.5));
    assert!(t.push(4, 3.0));
    assert_eq!(t.len(), 2);
    assert_eq!(pairs(&t.into_sorted_vec()), vec![(4, 3.0), (2, 2.0)]);
}
