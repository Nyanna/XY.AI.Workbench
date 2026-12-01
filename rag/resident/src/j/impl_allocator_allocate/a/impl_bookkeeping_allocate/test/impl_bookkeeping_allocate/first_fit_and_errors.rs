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
fn first_fit_and_errors() {
    let b = setupBookkeeping(100);
    assert_eq!(b.allocate(WBookkeeping, 0), Err(AllocError::ZeroLength));
    assert_eq!(
        b.allocate(ArenaKind::Workspace, 1),
        Err(AllocError::ArenaNotCreated {
            arena: ArenaKind::Workspace
        })
    );
    let a = b.allocate(WBookkeeping, 40).unwrap();
    let c = b.allocate(WBookkeeping, 40).unwrap();
    assert_eq!((a.offset(), c.offset()), (0, 40));
    assert_eq!(
        b.allocate(WBookkeeping, 30),
        Err(AllocError::OutOfSpace {
            arena: WBookkeeping,
            requested: 30,
            free: 20
        })
    );
    b.free(WBookkeeping, &a).unwrap();
    let d = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(d.offset(), 0);
    assert_eq!(b.live_bytes(WBookkeeping), 50);
}
