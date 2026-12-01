use crate::b::arena_capacities::ArenaCapacities;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::test_mib_gpu::TEST_MIBGpu;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::caps_gpu::capsGpu;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;

/// `None` when no usable Nvidia device is present.
pub(crate) fn backendGpu() -> Option<GpuBackendGpu> {
    match GpuBackendGpu::new(DeviceHandle::Gpu(0), capsGpu(), TEST_MIBGpu) {
        Ok(b) => Some(b),
        Err(BackendErrorMemory::DeviceMemoryUnavailable(reason)) => {
            eprintln!("skipped, no device: {reason}");
            None
        }
        Err(e) => panic!("unexpected error: {e}"),
    }
}
