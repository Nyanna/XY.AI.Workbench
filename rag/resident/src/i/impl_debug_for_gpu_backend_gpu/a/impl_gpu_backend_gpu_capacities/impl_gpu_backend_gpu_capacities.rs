use crate::b::arena_capacities::ArenaCapacities;
use crate::d::arena_set::ArenaSet;
use crate::h::gpu_backend_gpu::GpuBackendGpu;

impl GpuBackendGpu {
    pub(crate) fn capacities(&self) -> ArenaCapacities {
        self.arenas.capacities()
    }
}
