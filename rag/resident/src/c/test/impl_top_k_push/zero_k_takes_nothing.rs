use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;

#[test]
fn zero_k_takes_nothing() {
    let mut t = TopK::new(0);
    assert!(!t.push(1, 1.0));
    assert_eq!(t.k(), 0);
    assert_eq!(t.len(), 0);
    assert!(t.is_empty());
    assert!(t.into_sorted_vec().is_empty());
}
