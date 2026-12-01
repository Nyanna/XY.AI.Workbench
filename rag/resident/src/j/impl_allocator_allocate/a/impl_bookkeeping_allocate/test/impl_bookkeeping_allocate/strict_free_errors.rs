use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::free_error::FreeError;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::w_bookkeeping::WBookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::setup_bookkeeping::setupBookkeeping;
use std::result::Result::Err;

#[test]
fn strict_free_errors() {
    let b = setupBookkeeping(100);
    let r = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(
        b.free(ArenaKind::Staging, &r),
        Err(FreeError::ForeignArena {
            expected: ArenaKind::Staging,
            found: WBookkeeping
        })
    );
    let other_len = RegionHandle::new(WBookkeeping, r.offset(), 5, r.generation()).unwrap();
    assert_eq!(b.free(WBookkeeping, &other_len), Err(FreeError::Mismatch));
    let unknown = RegionHandle::new(WBookkeeping, 50, r.len(), r.generation()).unwrap();
    assert_eq!(b.free(WBookkeeping, &unknown), Err(FreeError::UnknownRegion));
    assert!(b.is_live(&r));
}
