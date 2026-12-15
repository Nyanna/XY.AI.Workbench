use crate::b::arena_capacities::ArenaCapacities;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::caps_gpu::capsGpu;
use crate::a::device_handle::DeviceHandle::CpuHandle;

#[test]
fn cpu_device_is_unavailable() {
    let err = GpuBackendGpu::new(CpuHandle, capsGpu(), 0).unwrap_err();
    assert!(matches!(err, BackendErrorMemory::DeviceMemoryUnavailable(_)));
}
