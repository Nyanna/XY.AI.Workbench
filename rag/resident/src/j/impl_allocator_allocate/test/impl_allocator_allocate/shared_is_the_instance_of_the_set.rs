use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::a::device_kind::DeviceKind;
use crate::b::region_handle::RegionHandle;
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::convert::AsRef;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::device_kind::DeviceKind::GpuKind;

#[test]
fn shared_is_the_instance_of_the_set() {
    let (bk, _a, _b) = setupAllocator();
    let set = AllocatorSet::new(
            bk,
            &[
                (
                    Arena {
                        kind: Weights,
                        capacity: CAP,
                    },
                    GpuKind,
                ),
            ],
        )
        .unwrap();
    assert!(set.shared(ArenaKind::Staging).is_none());
    let shared = set.shared(Weights).unwrap();
    assert!(std::ptr::eq(shared.as_ref(), set.allocator(ArenaKind::Weights).unwrap()));
    let before = shared.available();
    let r = shared.allocate(100).unwrap();
    assert!(std::ptr::eq(set.allocator_for(& r).unwrap(), shared.as_ref()));
    assert!(shared.available() < before);
    set.allocator_for(&r).unwrap().free(&r).unwrap();
    assert_eq!(shared.available(), before);
    assert_eq!(shared.pending_count(), 0);
}
