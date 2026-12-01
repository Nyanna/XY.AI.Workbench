use crate::h::gpu_backend_gpu::GpuBackendGpu;
use std::ops::Drop;

impl Drop for GpuBackendGpu {
    fn drop(&mut self) {
        self.shutdown();
    }
}
