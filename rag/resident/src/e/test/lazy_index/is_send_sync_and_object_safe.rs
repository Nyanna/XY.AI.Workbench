use crate::e::lazy_index::LazyIndex;
#[cfg(test)]
use crate::e::lazy_index::tests::test_lazy::TestLazy;
use std::marker::Send;
use std::marker::Sized;
use std::marker::Sync;

#[test]
fn is_send_sync_and_object_safe() {
    fn check<T: Send + Sync + ?Sized>() {}
    check::<dyn LazyIndex>();
    check::<TestLazy>();
}
