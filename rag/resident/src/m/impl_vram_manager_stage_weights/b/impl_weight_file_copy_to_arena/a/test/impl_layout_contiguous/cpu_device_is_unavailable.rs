use crate::b::arena_capacities::ArenaCapacities;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::caps_gpu::capsGpu;

#[test]
fn cpu_device_is_unavailable() {
    let err = GpuBackendGpu::new(DeviceHandle::Cpu, capsGpu(), 0).unwrap_err();
    assert!(matches!(err, BackendErrorMemory::DeviceMemoryUnavailable(_)));
}
