use crate::b::backend_error_memory::BackendErrorMemory;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;

pub(crate) fn free_all(f: &FixtureDevice) {
    for segment in f.sink.segments.lock().unwrap().drain(..) {
        f.backend.free(&segment.region).unwrap();
    }
}
