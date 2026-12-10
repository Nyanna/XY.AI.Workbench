use crate::b::allocator_error::AllocatorError;
use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::device_kind::DeviceKind;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::f::gpu_error::GpuError;
use crate::h::index_shared::IndexShared;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mock_backend_fixture::MockBackendFixture;
use std::default::Default;
use std::sync::Arc;

#[test]
fn a_set_without_the_index_segments_allocator_is_rejected() {
    let arenas = Arc::new(ArenaSet::new(ArenaCapacities::default()));
    let empty = AllocatorSet::new(Arc::new(Bookkeeping::new(arenas)), &[]).unwrap();
    let backend = MockBackendFixture::single();
    let err = IndexShared::new(Arc::new(empty), backend.table_sink(0), backend.root_slot(0))
        .err()
        .unwrap();
    assert!(matches!(err, GpuError::Memory(AllocatorError::AllocationFailed)), "{err:?}");
}
