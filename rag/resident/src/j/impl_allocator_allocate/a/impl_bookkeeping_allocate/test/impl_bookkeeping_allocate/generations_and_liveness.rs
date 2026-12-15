use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::free_error::FreeError;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::w_bookkeeping::WBookkeeping;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::setup_bookkeeping::setupBookkeeping;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Staging;

#[test]
fn generations_and_liveness() {
    let b = setupBookkeeping(100);
    let r0 = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(r0.generation(), Generation(0));
    assert!(b.is_live(&r0));
    b.free(WBookkeeping, &r0).unwrap();
    assert!(!b.is_live(&r0));
    assert_eq!(b.free(WBookkeeping, &r0), Err(FreeError::AlreadyFreed));
    let r1 = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(r1.generation(), Generation(1));
    assert!(b.is_live(&r1) && !b.is_live(&r0));
    assert_eq!(b.free(WBookkeeping, &r0), Err(FreeError::Mismatch));
    let s = b.allocate(Staging, 10).unwrap();
    assert_eq!(s.generation(), Generation(0));
}
