use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::d::event::Event;
use crate::a::generation::Generation;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::arena_cuda::arenaCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real::real;
use crate::a::arena_kind::ArenaKind::IndexSegments;

#[test]
fn an_unretained_device_fails_every_write() {
    let backend = real();
    let handle = RegionHandle::new(IndexSegments, 0, 8, Generation::INITIAL)
        .unwrap();
    assert!(backend.table_sink(0).write_visible(& handle, & [1]).is_err());
    assert!(backend.write_visible(0, & handle, 0, & [1]).is_err());
    assert!(backend.reserve_arena(0, arenaCuda(ArenaKind::Weights, 16)).is_err());
}
