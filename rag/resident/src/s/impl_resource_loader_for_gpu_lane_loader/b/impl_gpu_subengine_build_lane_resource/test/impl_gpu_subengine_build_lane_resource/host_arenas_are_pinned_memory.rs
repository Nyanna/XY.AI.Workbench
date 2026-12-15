use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::arena_cuda::arenaCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Workspace;

#[test]
fn host_arenas_are_pinned_memory() {
    let (backend, _) = retained();
    for kind in [Staging, MappedHost] {
        let region = backend.reserve_arena(0, arenaCuda(kind, MIBFixture)).unwrap();
        let mut zero = [1u8; 16];
        region.read(0, &mut zero).unwrap();
        assert_eq!(zero, [0u8; 16]);
        region.write(100, b"pinned").unwrap();
        let mut back = [0u8; 6];
        region.read(100, &mut back).unwrap();
        assert_eq!(& back, b"pinned");
        assert!(region.write(MIBFixture as usize - 2, & [1, 2, 3]).is_err());
    }
    let empty = backend.reserve_arena(0, arenaCuda(Staging, 0)).unwrap();
    assert!(empty.is_empty());
    let empty = backend.reserve_arena(0, arenaCuda(Workspace, 0)).unwrap();
    assert!(empty.is_empty());
}
