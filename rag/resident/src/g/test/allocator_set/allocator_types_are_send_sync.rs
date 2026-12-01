use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn allocator_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Allocator>();
    check::<AllocatorSet>();
}
