use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::a::generation::Generation;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::arena_cuda::arenaCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn a_write_becomes_visible_and_its_event_completes() {
    let (backend, _) = retained();
    let region = backend.reserve_arena(0, arenaCuda(IndexSegments, MIBFixture)).unwrap();
    let handle = RegionHandle::new(
            IndexSegments,
            256,
            1024,
            Generation::INITIAL,
        )
        .unwrap();
    let bytes: Vec<u8> = (0..200u32).map(|i| i as u8).collect();
    let event = backend.write_visible(0, &handle, 16, &bytes).unwrap();
    event.wait().unwrap();
    assert!(event.is_complete().unwrap());
    let mut back = vec![0u8; bytes.len()];
    region.read(256 + 16, &mut back).unwrap();
    assert_eq!(back, bytes);
    assert!(backend.write_visible(0, & handle, 1000, & [0u8; 100]).is_err());
    let other = RegionHandle::new(Weights, 0, 64, Generation::INITIAL)
        .unwrap();
    assert!(backend.write_visible(0, & other, 0, & [1]).is_err());
    let empty = backend.write_visible(0, &handle, 0, &[]).unwrap();
    empty.wait().unwrap();
}
