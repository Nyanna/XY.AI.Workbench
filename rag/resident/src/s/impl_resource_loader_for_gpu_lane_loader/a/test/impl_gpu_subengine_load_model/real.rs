use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use std::sync::Arc;

pub(crate) fn real() -> Arc<CudaBackend> {
    let backend = Arc::new(CudaBackend::new());
    let devices = backend.devices().expect("CUDA driver is available");
    assert!(! devices.is_empty(), "no CUDA device found");
    backend
}
