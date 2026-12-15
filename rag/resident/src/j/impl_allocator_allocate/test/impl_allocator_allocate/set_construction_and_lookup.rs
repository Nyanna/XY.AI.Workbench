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
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

#[test]
fn set_construction_and_lookup() {
    let (bk, a, _b) = setupAllocator();
    let set = AllocatorSet::new(
            Arc::clone(&bk),
            &[
                (
                    Arena {
                        kind: Weights,
                        capacity: CAP,
                    },
                    GpuKind,
                ),
                (
                    Arena {
                        kind: Staging,
                        capacity: 512,
                    },
                    CpuKind,
                ),
            ],
        )
        .unwrap();
    assert_eq!(set.len(), 2);
    assert!(! set.is_empty());
    assert_eq!(set.size_hint(ArenaKind::Weights), Some(CAP));
    assert_eq!(set.size_hint(ArenaKind::Staging), Some(512));
    assert_eq!(set.size_hint(ArenaKind::Workspace), None);
    assert!(set.allocator(ArenaKind::Workspace).is_none());
    let wa = set.allocator(Weights).unwrap();
    assert_eq!(wa.device_kind(), DeviceKind::GpuKind);
    let r = wa.allocate(10).unwrap();
    assert_eq!(set.allocator_for(& r).unwrap().arena(), ArenaKind::Weights);
    assert!(a.is_live(& r));
    wa.free(&r).unwrap();
    assert!(set.allocator_for(& r).is_ok());
}
