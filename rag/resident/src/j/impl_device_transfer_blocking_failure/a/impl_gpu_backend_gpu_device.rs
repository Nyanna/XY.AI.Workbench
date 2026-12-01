use crate::a::device_handle::DeviceHandle;
use crate::h::gpu_backend_gpu::GpuBackendGpu;

impl GpuBackendGpu {
    pub(crate) fn device(&self) -> DeviceHandle {
        self.device
    }
}
