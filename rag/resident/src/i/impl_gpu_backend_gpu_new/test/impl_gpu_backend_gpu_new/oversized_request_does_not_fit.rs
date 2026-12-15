use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget_error::BudgetError;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use std::default::Default;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::b::backend_error_memory::BackendErrorMemory::Budget;
use crate::b::backend_error_memory::BackendErrorMemory::DeviceMemoryUnavailable;

#[test]
fn oversized_request_does_not_fit() {
    let mut caps = ArenaCapacities::default();
    caps.set(Weights, u64::MAX / 2);
    match GpuBackendGpu::new(GpuHandle(0), caps, 0) {
        Err(Budget(_)) | Err(DeviceMemoryUnavailable(_)) => {}
        other => panic!("unexpected: {other:?}"),
    }
}
