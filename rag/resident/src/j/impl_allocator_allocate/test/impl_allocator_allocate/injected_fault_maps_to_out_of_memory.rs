use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn injected_fault_maps_to_out_of_memory() {
    let (bk, a, _b) = setupAllocator();
    bk.inject_alloc_failure(Weights, 1);
    assert!(
        matches!(a.allocate(10), Err(AllocatorError::OutOfMemory { arena :
        ArenaKind::Weights, requested : 10, free : CAP, }))
    );
    assert!(a.allocate(10).is_ok());
}
