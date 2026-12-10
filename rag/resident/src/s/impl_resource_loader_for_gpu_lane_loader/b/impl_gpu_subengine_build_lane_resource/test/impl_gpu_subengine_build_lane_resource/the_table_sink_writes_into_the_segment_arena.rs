use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::a::generation::Generation;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::arena_cuda::arenaCuda;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;

#[test]
fn the_table_sink_writes_into_the_segment_arena() {
    let (backend, _) = retained();
    let region = backend.reserve_arena(0, arenaCuda(ArenaKind::IndexSegments, MIBFixture)).unwrap();
    let sink = backend.table_sink(0);
    let handle = RegionHandle::new(
            ArenaKind::IndexSegments,
            512,
            64,
            Generation::INITIAL,
        )
        .unwrap();
    sink.write_visible(&handle, &[7u8; 64]).unwrap();
    let mut back = [0u8; 64];
    region.read(512, &mut back).unwrap();
    assert_eq!(back, [7u8; 64]);
    let beyond = RegionHandle::new(
        ArenaKind::IndexSegments,
        MIBFixture - 8,
        8,
        Generation::INITIAL,
        )
        .unwrap();
    assert!(sink.write_visible(& beyond, & [0u8; 16]).is_err());
}
