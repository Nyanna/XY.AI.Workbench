use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::w_bookkeeping::WBookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::setup_bookkeeping::setupBookkeeping;
use std::result::Result::Err;

#[test]
fn zero_capacity() {
    let b = setupBookkeeping(0);
    assert_eq!(
        b.allocate(WBookkeeping, 1),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 1,
            free: 0
        })
    );
}
