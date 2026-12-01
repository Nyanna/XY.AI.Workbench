use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::device_transfer::DeviceTransfer;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::memory_backend::MemoryBackend;
use crate::b::region_handle::RegionHandle;
use log::warn;
use std::result::Result::Err;

impl DeviceTransfer {
    pub(crate) fn free_region_deferred(&self, region: &RegionHandle, event: Event) {
        if let Err(e) = self.backend.free_deferred(region, event) {
            warn!("region could not be freed deferred: {e}");
        }
    }
}
