use crate::b::top_k::TopK;

#[test]
fn equal_candidate_does_not_displace() {
    let mut t = TopK::new(1);
    assert!(t.push(4, 1.0));
    assert!(!t.push(4, 1.0));
    assert_eq!(t.len(), 1);
}
