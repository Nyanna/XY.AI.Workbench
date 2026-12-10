use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::budget::Budget;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::memory_backend::MemoryBackend;
#[cfg(test)]
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::test_mib_gpu::TEST_MIBGpu;
#[cfg(test)]
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use std::option::Option::Some;
use std::result::Result::Ok;

#[test]
fn creation_reports_layout_and_zeroed_state() {
    let Some(b) = backendGpu() else { return };
    let c = b.capacities();
    assert_eq!(c.get(ArenaKind::Staging), 0);
    assert_eq!(c.get(ArenaKind::Weights), 8 * TEST_MIBGpu);
    assert!(b.mapped_device_addr().is_some());
    assert_eq!(b.device(), DeviceHandle::Gpu(0));
    assert_eq!(b.available(ArenaKind::Staging), Ok(0));
    assert_eq!(b.available(ArenaKind::Weights), Ok(8 * TEST_MIBGpu));
    let budget = b.budget().unwrap();
    assert!(budget.total >= budget.free && budget.total > 0);
    assert_eq!(budget.generation_reserve, 0);
}
