use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::device_kind::DeviceKind;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;

#[test]
fn empty_set() {
    let (bk, _a, _b) = setupAllocator();
    let set = AllocatorSet::new(bk, &[]).unwrap();
    assert_eq!(set.len(), 0);
    assert!(set.is_empty());
}
