use crate::e::lazy_index::LazyIndex;
#[cfg(test)]
use crate::e::lazy_index::tests::test_lazy::TestLazy;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn usable_through_trait_object() {
    let lazy: Arc<dyn LazyIndex> = Arc::new(TestLazy::new(0, None));
    let a = lazy.get().unwrap();
    assert!(Arc::ptr_eq(& a, & lazy.get().unwrap()));
}
