use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::result::Result::Err;

#[test]
fn allocate_errors() {
    let (_bk, a, _b) = setupAllocator();
    assert_eq!(a.allocate(0), Err(AllocatorError::AllocationFailed));
    let _r = a.allocate(1000).unwrap();
    assert_eq!(
        a.allocate(100), Err(AllocatorError::OutOfMemory { arena : ArenaKind::Weights,
        requested : 100, free : 24, })
    );
    assert_eq!(a.available(), 24);
}
