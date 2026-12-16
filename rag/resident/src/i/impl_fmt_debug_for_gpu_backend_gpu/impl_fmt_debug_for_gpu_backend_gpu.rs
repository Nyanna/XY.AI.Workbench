use crate::b::arena_capacities::ArenaCapacities;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use std::fmt;

impl fmt::Debug for GpuBackendGpu {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuBackend")
            .field("device", &self.device)
            .field("capacities", &self.capacities())
            .finish()
    }
}
