use crate::c::access_region::AccessRegion;
use crate::a::addr::Addr;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::a::generation::Generation;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::arena_cuda::arenaCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;
use std::ops::Fn;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn device_addresses_follow_the_region_offsets() {
    let (backend, _) = retained();
    assert!(
        backend.device_base(0, & RegionHandle::new(ArenaKind::IndexSegments, 0, 16,
        Generation::INITIAL).unwrap()).is_none()
    );
    let _region = backend
        .reserve_arena(0, arenaCuda(IndexSegments, MIBFixture))
        .unwrap();
    let at = |offset: u64| {
        let handle = RegionHandle::new(
                IndexSegments,
                offset,
                256,
                Generation::INITIAL,
            )
            .unwrap();
        backend.device_base(0, &handle).unwrap().0
    };
    let base = at(0);
    assert_ne!(base, 0);
    assert_eq!(at(4096), base + 4096);
    let beyond = RegionHandle::new(
        IndexSegments,
        MIBFixture,
        256,
        Generation::INITIAL,
        )
        .unwrap();
    assert!(backend.device_base(0, & beyond).is_none());
    let other = RegionHandle::new(Weights, 0, 64, Generation::INITIAL)
        .unwrap();
    assert!(backend.device_base(0, & other).is_none());
}
