use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::pinned_buffer::PinnedBuffer;

pub(crate) fn pinned(b: &GpuBackendGpu, data: &[u8]) -> PinnedBuffer {
    let mut buf = b.allocate_pinned(data.len()).unwrap();
    buf.as_mut_slice().copy_from_slice(data);
    buf
}
