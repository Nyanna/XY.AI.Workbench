use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::arena_cuda::arenaCuda;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;
use std::iter::Iterator;
use std::mem::drop;
use std::vec::Vec;

#[test]
fn device_arenas_are_real_zeroed_vram() {
    let (backend, _) = retained();
    let before = backend.memory_query(0).query().unwrap().free;
    let region = backend.reserve_arena(0, arenaCuda(ArenaKind::Weights, 256 * MIBFixture)).unwrap();
    let during = backend.memory_query(0).query().unwrap().free;
    assert!(during + 200 * MIBFixture <= before, "before {before}, during {during}");
    assert_eq!(region.len() as u64, 256 * MIBFixture);
    let mut probe = vec![0xAAu8; 4096];
    region.read(1000, &mut probe).unwrap();
    assert!(probe.iter().all(| b | * b == 0));
    let data: Vec<u8> = (0..5000u32).map(|i| (i % 251) as u8).collect();
    region.write(12_345, &data).unwrap();
    let mut back = vec![0u8; data.len()];
    region.read(12_345, &mut back).unwrap();
    assert_eq!(back, data);
    let last = region.len();
    assert!(region.write(last - 1, & [1, 2]).is_err());
    assert!(region.read(last, & mut [0u8; 1]).is_err());
    drop(region);
    let after = backend.memory_query(0).query().unwrap().free;
    assert!(after + 100 * MIBFixture >= before, "before {before}, after {after}");
}
