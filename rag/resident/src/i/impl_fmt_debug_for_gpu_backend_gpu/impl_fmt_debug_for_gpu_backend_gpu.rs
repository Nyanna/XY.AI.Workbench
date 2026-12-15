use crate::b::arena_capacities::ArenaCapacities;
use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for GpuBackendGpu {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("GpuBackend")
            .field("device", &self.device)
            .field("capacities", &self.capacities())
            .finish()
    }
}
