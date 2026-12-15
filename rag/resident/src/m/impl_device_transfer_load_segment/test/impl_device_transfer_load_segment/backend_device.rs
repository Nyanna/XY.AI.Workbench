use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::test_mib_device::TEST_MIBDevice;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::b::backend_error_memory::BackendErrorMemory::DeviceMemoryUnavailable;

pub(crate) fn backendDevice() -> Option<Arc<GpuBackendGpu>> {
    let mut caps = ArenaCapacities::default();
    caps.set(Weights, 8 * TEST_MIBDevice);
    caps.set(IndexSegments, 8 * TEST_MIBDevice);
    caps.set(Workspace, 8 * TEST_MIBDevice);
    caps.set(Staging, 4 * TEST_MIBDevice);
    caps.set(ParameterBlock, TEST_MIBDevice);
    caps.set(MappedHost, 2 * TEST_MIBDevice);
    match GpuBackendGpu::new(GpuHandle(0), caps, TEST_MIBDevice) {
        Ok(b) => Some(Arc::new(b)),
        Err(DeviceMemoryUnavailable(_)) => None,
        Err(e) => panic!("unexpected error: {e}"),
    }
}
