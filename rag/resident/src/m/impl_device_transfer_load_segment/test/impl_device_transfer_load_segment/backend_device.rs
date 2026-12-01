use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::test_mib_device::TEST_MIBDevice;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;

pub(crate) fn backendDevice() -> Option<Arc<GpuBackendGpu>> {
    let mut caps = ArenaCapacities::default();
    caps.set(ArenaKind::Weights, 8 * TEST_MIBDevice);
    caps.set(ArenaKind::IndexSegments, 8 * TEST_MIBDevice);
    caps.set(ArenaKind::Workspace, 8 * TEST_MIBDevice);
    caps.set(ArenaKind::Staging, 4 * TEST_MIBDevice);
    caps.set(ArenaKind::ParameterBlock, TEST_MIBDevice);
    caps.set(ArenaKind::MappedHost, 2 * TEST_MIBDevice);
    match GpuBackendGpu::new(DeviceHandle::Gpu(0), caps, TEST_MIBDevice) {
        Ok(b) => Some(Arc::new(b)),
        Err(BackendErrorMemory::DeviceMemoryUnavailable(reason)) => {
            eprintln!("skipped, no device: {reason}");
            None
        }
        Err(e) => panic!("unexpected error: {e}"),
    }
}
