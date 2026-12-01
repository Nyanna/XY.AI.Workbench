use crate::e::lazy_index::LazyIndex;
#[cfg(test)]
use crate::e::lazy_index::tests::test_lazy::TestLazy;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn failure_is_not_cached() {
    let lazy = TestLazy::new(2, None);
    assert_eq!(lazy.get().err().as_deref(), Some("open failed"));
    assert_eq!(lazy.get().err().as_deref(), Some("open failed"));
    let a = lazy.get().unwrap();
    assert!(Arc::ptr_eq(& a, & lazy.get().unwrap()));
    assert_eq!(lazy.attempts.load(Ordering::SeqCst), 3);
}
