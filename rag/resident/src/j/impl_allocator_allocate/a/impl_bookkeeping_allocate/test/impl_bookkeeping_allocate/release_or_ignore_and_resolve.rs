use crate::b::alloc_error::AllocError;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::region_handle::RegionHandle;
use crate::g::impl_bookkeeping_release_or_ignore::a::release_outcome::ReleaseOutcome;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::w_bookkeeping::WBookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::impl_bookkeeping_allocate::tests::setup_bookkeeping::setupBookkeeping;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn release_or_ignore_and_resolve() {
    let b = setupBookkeeping(100);
    let r = b.allocate(WBookkeeping, 10).unwrap();
    assert_eq!(b.resolve(&r), Some((0, 10)));
    assert_eq!(b.release_or_ignore(&r), ReleaseOutcome::Released);
    assert_eq!(b.release_or_ignore(&r), ReleaseOutcome::IgnoredStale);
    assert_eq!(b.resolve(&r), None);
    assert_eq!(b.live_bytes(WBookkeeping), 0);
}
