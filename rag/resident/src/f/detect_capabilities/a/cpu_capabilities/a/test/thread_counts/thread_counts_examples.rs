use crate::f::detect_capabilities::a::cpu_capabilities::a::thread_counts::thread_counts;

#[test]
fn thread_counts_examples() {
    assert_eq!(thread_counts(1), vec![1]);
    assert_eq!(thread_counts(6), vec![1, 2, 4, 6]);
    assert_eq!(thread_counts(8), vec![1, 2, 4, 8]);
    assert_eq!(thread_counts(0), vec![1]);
    assert_eq!(thread_counts(2), vec![1, 2]);
    assert_eq!(thread_counts(3), vec![1, 2, 3]);
    assert_eq!(thread_counts(16), vec![1, 2, 4, 8, 16]);
}
