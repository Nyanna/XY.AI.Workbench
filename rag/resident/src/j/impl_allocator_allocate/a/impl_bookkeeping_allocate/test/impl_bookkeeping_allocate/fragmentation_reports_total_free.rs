use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::free_error::FreeError;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::w_bookkeeping::WBookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::setup_bookkeeping::setupBookkeeping;
use std::result::Result::Err;

#[test]
fn fragmentation_reports_total_free() {
    let b = setupBookkeeping(30);
    let x = b.allocate(WBookkeeping, 10).unwrap();
    let _y = b.allocate(WBookkeeping, 10).unwrap();
    let z = b.allocate(WBookkeeping, 10).unwrap();
    b.free(WBookkeeping, &x).unwrap();
    b.free(WBookkeeping, &z).unwrap();
    assert_eq!(
        b.allocate(WBookkeeping, 20),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 20,
            free: 20
        })
    );
}
