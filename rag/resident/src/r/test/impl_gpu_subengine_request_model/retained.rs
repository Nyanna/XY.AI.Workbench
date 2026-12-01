use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::real::real;
use std::sync::Arc;

pub(crate) fn retained() -> (Arc<CudaBackend>, GpuDeviceInfo) {
    let backend = real();
    let info = backend.devices().unwrap().remove(0);
    backend.retain_primary_context(info.ordinal).unwrap();
    (backend, info)
}
