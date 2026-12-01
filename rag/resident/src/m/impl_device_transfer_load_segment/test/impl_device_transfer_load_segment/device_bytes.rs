use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::b::region_handle::RegionHandle;
use std::vec::Vec;

pub(crate) fn device_bytes(backend: &GpuBackendGpu, segment: &LoadedSegmentDeviceTransfer) -> Vec<u8> {
    let buffer = backend.allocate_pinned(segment.region.len() as usize).unwrap();
    backend.download(&segment.region, &buffer).unwrap().wait().unwrap();
    buffer.as_slice().to_vec()
}
