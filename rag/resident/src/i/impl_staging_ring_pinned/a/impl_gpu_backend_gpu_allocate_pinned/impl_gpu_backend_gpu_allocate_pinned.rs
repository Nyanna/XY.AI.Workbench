use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::pinned_buffer::PinnedBuffer;
use crate::c::unavailable_gpu::unavailableGpu;
use std::result::Result;

impl GpuBackendGpu {
    pub(crate) fn allocate_pinned(&self, len: usize) -> Result<PinnedBuffer, BackendErrorMemory> {
        PinnedBuffer::allocate(&self.ctx, len).map_err(unavailableGpu)
    }
}
