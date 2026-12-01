use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn immediate_free() {
    let (_bk, a, _b) = setupAllocator();
    let r = a.allocate(200).unwrap();
    assert_eq!(a.free(& r), Ok(()));
    assert_eq!(a.available(), CAP);
    assert!(! a.is_live(& r));
    assert_eq!(a.free(& r), Err(AllocatorError::StaleRegion));
    assert_eq!(a.available(), CAP);
}
