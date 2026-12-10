use crate::b::backend_error_memory::BackendErrorMemory;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::pinned_buffer::PinnedBuffer;
#[cfg(test)]
use crate::m::impl_device_transfer_load_mapped::a::impl_device_transfer_load_mapped_blocking::a::impl_device_transfer_try_mapped::a::impl_gpu_backend_gpu_mapped_write::tests::backend_gpu::backendGpu;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn pinned_buffers_are_zeroed_and_sized() {
    let Some(b) = backendGpu() else { return };
    let buf = b.allocate_pinned(4096).unwrap();
    assert_eq!(buf.len(), 4096);
    assert!(buf.as_slice().iter().all(|& v | v == 0));
    assert!(b.allocate_pinned(0).unwrap().is_empty());
    assert!(
        matches!(b.allocate_pinned(usize::MAX),
        Err(BackendErrorMemory::DeviceMemoryUnavailable(_)))
    );
}
