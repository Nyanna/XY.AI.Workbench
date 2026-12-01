use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;

#[test]
fn allocate_and_available() {
    let (_bk, a, _b) = setupAllocator();
    let r = a.allocate(100).unwrap();
    assert_eq!(r.arena(), ArenaKind::Weights);
    assert_eq!(r.len(), 100);
    assert_eq!(a.available(), CAP - 100);
    assert!(a.is_live(& r));
}
