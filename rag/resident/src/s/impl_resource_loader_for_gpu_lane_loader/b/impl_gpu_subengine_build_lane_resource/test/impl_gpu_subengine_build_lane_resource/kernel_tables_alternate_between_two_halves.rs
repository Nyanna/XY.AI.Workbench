use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::arena_cuda::arenaCuda;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Update;

#[test]
fn kernel_tables_alternate_between_two_halves() {
    let (backend, _) = retained();
    let region = backend
        .reserve_arena(0, arenaCuda(ParameterBlock, 4096))
        .unwrap();
    let mut lane = Lane::new(
        LaneConfig::preset(Update, GpuHandle(0)),
        None,
    );
    let a = vec![1u8; 100];
    let b = vec![2u8; 300];
    let first = backend.write_kernel_table(0, &mut lane, &a).unwrap();
    let second = backend.write_kernel_table(0, &mut lane, &b).unwrap();
    assert_eq!(second - first, 2048);
    let mut back = vec![0u8; 300];
    region.read(0, &mut back[..100]).unwrap();
    assert_eq!(& back[..100], & a[..]);
    region.read(2048, &mut back).unwrap();
    assert_eq!(back, b);
    let third = backend.write_kernel_table(0, &mut lane, &[3u8; 8]).unwrap();
    assert_eq!(third, first);
    let mut again = [0u8; 8];
    region.read(0, &mut again).unwrap();
    assert_eq!(again, [3u8; 8]);
    assert!(backend.write_kernel_table(0, & mut lane, & vec![0u8; 2049]).is_err());
}
