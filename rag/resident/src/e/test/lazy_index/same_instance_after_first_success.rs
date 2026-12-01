use crate::e::lazy_index::LazyIndex;
#[cfg(test)]
use crate::e::lazy_index::tests::test_lazy::TestLazy;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn same_instance_after_first_success() {
    let lazy = TestLazy::new(0, None);
    let a = lazy.get().unwrap();
    let b = lazy.get().unwrap();
    assert!(Arc::ptr_eq(& a, & b));
    assert_eq!(lazy.attempts.load(Ordering::SeqCst), 1);
}
