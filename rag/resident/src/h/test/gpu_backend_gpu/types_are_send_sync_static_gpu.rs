use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::pinned_buffer::PinnedBuffer;
#[cfg(test)]
use crate::h::gpu_backend_gpu::tests::assert_thread_safe::assert_thread_safe;

#[test]
fn types_are_send_sync_staticGpu() {
    assert_thread_safe::<GpuBackendGpu>();
    assert_thread_safe::<PinnedBuffer>();
    assert_thread_safe::<BackendErrorMemory>();
}
