use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::a::device_kind::DeviceKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn set_rejects_duplicates_and_unknown_arena() {
    let (bk, _a, _b) = setupAllocator();
    let arena = Arena {
        kind: ArenaKind::Weights,
        capacity: CAP,
    };
    let dup = AllocatorSet::new(
        Arc::clone(&bk),
        &[(arena, DeviceKind::Gpu), (arena, DeviceKind::Cpu)],
    );
    assert_eq!(dup.err(), Some(AllocatorSetError::DuplicateArena(ArenaKind::Weights)));
    let set = AllocatorSet::new(Arc::clone(&bk), &[(arena, DeviceKind::Gpu)]).unwrap();
    let foreign = RegionHandle::new(ArenaKind::Staging, 0, 8, Generation::INITIAL)
        .unwrap();
    assert_eq!(set.allocator_for(& foreign).err(), Some(AllocatorError::StaleRegion));
}
