use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;

#[test]
fn free_memory_is_queried_from_the_driver() {
    let (backend, info) = retained();
    let mem = backend.memory_query(0).query().unwrap();
    assert!(mem.free > 0 && mem.free <= mem.total);
    assert_eq!(mem.total, info.total_memory);
}
