use crate::f::allocator::Allocator;
use crate::b::allocator_error::AllocatorError;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::device_kind::DeviceKind;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::setup_allocator::setupAllocator;
use std::result::Result::Err;

#[test]
fn allocate_arena_not_created() {
    let (bk, _a, _b) = setupAllocator();
    let lone = Allocator::new(
        Arena {
            kind: ArenaKind::Workspace,
            capacity: 64,
        },
        DeviceKind::Gpu,
        bk,
    );
    assert_eq!(lone.allocate(8), Err(AllocatorError::AllocationFailed));
}
