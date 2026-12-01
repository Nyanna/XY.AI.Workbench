use crate::f::allocator::Allocator;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::a::device_kind::DeviceKind;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;

#[test]
fn accessors() {
    let (_bk, a, b) = setupAllocator();
    assert_eq!(a.arena(), ArenaKind::Weights);
    assert_eq!(a.capacity(), CAP);
    assert_eq!(a.device_kind(), DeviceKind::Gpu);
    assert_eq!(b.arena(), ArenaKind::Staging);
    assert_eq!(b.capacity(), 512);
    assert_eq!(b.device_kind(), DeviceKind::Cpu);
    assert_eq!(a.available(), CAP);
    assert_eq!(a.pending_count(), 0);
}
