use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::w_bookkeeping::WBookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::setup_bookkeeping::setupBookkeeping;
use std::result::Result::Err;

#[test]
fn fault_injection() {
    let b = setupBookkeeping(100);
    b.inject_alloc_failure(WBookkeeping, 2);
    assert_eq!(b.allocate(WBookkeeping, 0), Err(AllocError::ZeroLength));
    assert!(b.allocate(ArenaKind::Staging, 5).is_ok());
    assert_eq!(
        b.allocate(WBookkeeping, 5),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 5,
            free: 100
        })
    );
    assert!(b.allocate(WBookkeeping, 5).is_err());
    let r = b.allocate(WBookkeeping, 5).unwrap();
    assert_eq!((r.offset(), r.generation()), (0, Generation(0)));
    b.inject_alloc_failure(WBookkeeping, 5);
    b.clear_alloc_failure(WBookkeeping);
    assert!(b.allocate(WBookkeeping, 5).is_ok());
}
