use crate::f::detect_capabilities::a::cpu_capabilities::a::thread_counts::thread_counts;
use std::iter::Iterator;
use std::option::Option::Some;

#[test]
fn thread_counts_extremes_do_not_panic() {
    let v = thread_counts(usize::MAX);
    assert_eq!(v.first(), Some(& 1));
    assert_eq!(v.last(), Some(& u32::MAX));
    assert!(v.windows(2).all(| w | w[0] < w[1]));
}
